use crate::*;

pub fn doit(excel: &Vec<Lancamento>, csv:&Vec<Lancamento> ) -> Vec<ItemReconciliado>{
    let mut awser: Vec<ItemReconciliado> = Vec::new();
    excel.iter().for_each(|f|{
        if let Some(csv_element) = 
        csv.iter().find(|c| {
            f.data == c.data && 
            f.valor == c.valor && 
            !awser.iter().any(|a| a.csv == c.numero_linha)  
        }){
            awser.push(ItemReconciliado{
                csv:csv_element.numero_linha,
                excel:f.numero_linha,
                codigo: Codigo::Exato("Exato".to_string())
            });
        }
        else{
            if let Some(csv_element) = 
            csv.iter().find(|c| {
                f.data.abs_diff(c.data) < Days::new(4) && //até 3 dias de diferenca
                f.valor == c.valor && 
                !awser.iter().any(|a| a.csv == c.numero_linha)  
            }){
                awser.push(ItemReconciliado{
                    csv:csv_element.numero_linha,
                    excel:f.numero_linha,
                    codigo: Codigo::DataProxima("Data proxima".to_string())
                });
            }
            else{
                if let Some(csv_element) = 
                csv.iter().find(|c| {
                    f.valor == c.valor && 
                    !awser.iter().any(|a| a.csv == c.numero_linha)  
                }){
                    awser.push(ItemReconciliado{
                        csv:csv_element.numero_linha,
                        excel:f.numero_linha,
                        codigo: Codigo::DataDiferente("Data diferente".to_string())
                    });
                }
                else{
                    if let Some(csv_element) = 
                    csv.iter().find(|c| {
                        (f.valor - c.valor).abs()<=CENTAVOS_DIFERENCA && 
                        !awser.iter().any(|a| a.csv == c.numero_linha)  
                    }){
                        awser.push(ItemReconciliado{
                            csv:csv_element.numero_linha,
                            excel:f.numero_linha,
                            codigo: Codigo::Centavos("Dife centavos".to_string())
                        });
                    }
                    else{
                        awser.push(ItemReconciliado{
                            csv:-1,
                            excel:f.numero_linha,
                            codigo: Codigo::NaoEncontradoExcel("Nao Excel".to_string())
                        });
                    }
                }
            }
        }
    });
    if let Some(not_match) = csv.iter().find(|c| !awser.iter().any(|a| a.csv == c.numero_linha)){
        awser.push(ItemReconciliado{
            csv:not_match.numero_linha,
            excel:-1,
            codigo: Codigo::NaoEncontradoCvs("Nao Csv".to_string())
        });
    }
    awser
}

#[cfg(test)]
mod test {
    use chrono::{NaiveDate, Days};
    // use chrono::{Datelike, NaiveDate, NaiveDateTime, Days};
    use crate::control::doit;
    use crate::*;

    fn day_test()->NaiveDate{
        NaiveDate::from_ymd_opt(2015,3,14).unwrap()
    }
    fn add_day_test(d: &NaiveDate, dias: i32)->NaiveDate{
        d.checked_add_days(Days::new(dias as u64)).unwrap()
    }
    fn return_lancamento()->Lancamento{
        Lancamento{
            numero_linha:1,
            data:day_test(),
            valor:1.1,
            info: to_fixed_bytes(&"")
        }
    }

    #[test]
    fn doit_exact() {
        let l =  return_lancamento();
        let a = vec![l.clone()];
        let b = vec![l.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==1);
        assert!(matches!(v[0].codigo,Codigo::Exato(_)));
    }
    #[test]
    fn doit_not_exact() {
        let l = return_lancamento();
        let a = vec![Lancamento{
            valor:1.2,
            ..l}];
        let b = vec![l.clone()];
        let v = doit(&a,&b);
        assert_eq!(2,v.len());
        assert!(matches!( v[0].codigo,Codigo::NaoEncontradoExcel(_)));
        assert!(matches!( v[1].codigo,Codigo::NaoEncontradoCvs(_)));

    }
    #[test]
    fn doit_exact2() {
        let l =  return_lancamento();
        let m = Lancamento{
            valor:2.0,
            numero_linha:2,
            ..l
        };
        let a = vec![l.clone(),m.clone()];
        let b = vec![l.clone(),m.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==2);
        assert!(matches!( v[0].codigo,Codigo::Exato(_)));
    }
    #[test]
    fn doit_exact3() {
        let l =  return_lancamento();
        let m = Lancamento{
            valor:2.0,
            numero_linha:2,
            data: add_day_test(&day_test(),2),
            info: to_fixed_bytes(&"")
        };
        let a = vec![m.clone(),l.clone()];
        let b = vec![l.clone(),m.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==2);
        assert!(matches!( v[0].codigo,Codigo::Exato(_)));
        assert!(matches!( v[1].codigo,Codigo::Exato(_)));
    }
    #[test]
    fn doit_data_proxima() {
        let l1 =  return_lancamento();
        let m1 = Lancamento{
            valor:2.0,
            numero_linha:2,
            data: add_day_test(&day_test(),2),
            info: to_fixed_bytes(&"")
        };
        let l2 = Lancamento{
            data: add_day_test(&l1.data, 2),
            ..l1
        };
        let m2 = Lancamento{
            data: add_day_test(&m1.data, 2),
            ..m1
        };

        let a = vec![m1.clone(),l1.clone()];
        let b = vec![l2.clone(),m2.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==2);
        assert!(matches!( v[0].codigo,Codigo::DataProxima(_)));
        assert!(matches!( v[1].codigo,Codigo::DataProxima(_)));
    }
    #[test]
    fn doit_data_diferente() {
        let l =  return_lancamento();
        let m = Lancamento{
            data:add_day_test(&l.data, 20),
            ..l
        };
        let a = vec![l.clone()];
        let b = vec![m.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==1);
        assert!(matches!( v[0].codigo,Codigo::DataDiferente(_)));

    }
    #[test]
    fn doit_centavos() {
        let l =  return_lancamento();
        let m = Lancamento{
            data:add_day_test(&l.data, 20),
            valor: l.valor+CENTAVOS_DIFERENCA-0.01,
            ..l
        };
        let a = vec![l.clone()];
        let b = vec![m.clone()];
        let v = doit(&a,&b);
        assert!(v.len()==1);
        assert!(matches!( v[0].codigo,Codigo::Centavos(_)));
    }

}
