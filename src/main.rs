use umya_spreadsheet::{self, Workbook, Worksheet};
use core::f32;
use std::{fs::File, io::{BufRead, BufReader}, num::FpCategory::Infinite, path::Path};
use chrono::{NaiveDate, Duration, Days};
use regex::Regex;

#[derive(PartialEq,Debug)]
enum Codigo{
    Exato(String),
    Centavos(String),
    DataProxima(String),
    DataDiferente(String),
    NaoEncontradoCvs(String),
    NaoEncontradoExcel(String)
}
#[derive(Clone,Debug)]
struct Lancamento{
    numero_linha: i32,
    data: NaiveDate,
    valor: f32,
    info: [u8;128],
}

fn to_fixed_bytes(s: &str) -> [u8; 128] {
    let mut buf = [0u8; 128];
    let bytes = s.as_bytes();
    let len = bytes.len().min(128);
    buf[..len].copy_from_slice(&bytes[..len]);
    buf
}

// Na struct fica só uma linha:
// info: to_fixed_bytes(&linha),
fn parse_excel_data(s: &str)->Option<NaiveDate>{
    let match_data = Regex::new(r"\d{5,}").unwrap();
    let base_date = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
    if match_data.is_match(s){
        if let Ok(n) = s.parse::<i32>() {
            return Some(base_date + Duration::days(n as i64))
        }
    }
    None
}

fn parse_data(s: &str)->Option<NaiveDate>{
    let match_data = Regex::new(r"\d{4}-\d{2}-\d{2}").unwrap();
    if match_data.is_match(s){
        if let Ok(data) = NaiveDate::parse_from_str(s, "%Y-%m-%d"){
            return Some(data);
        }
    }
    None
}
fn troca_sinal(f:f32)->f32{
    f*-1.0
}
fn parse_valor(s:&str)-> Option<f32>{
    let match_data = Regex::new(r"\d+(,){0,1}\d*").unwrap();
    if match_data.is_match(s){
        return Some(s.replace(',',".").parse::<f32>().unwrap())
    }
    None
}
struct Csv{
    path: String,
}
impl Csv{
    pub fn new(p: &str)-> Csv{
        let path = Path::new(p);

        if !path.exists() {
            panic!("Path exists!");
        }
        if !path.is_file() {
            panic!("It is a valid file!");
        }
        return Csv{
            path:p.to_string()
        }
    }
    pub fn list(&self)->Vec<Lancamento>{
        const ACCOUNT: usize = 2;
        const AMOUNT: usize = 3;
        const DATE: usize = 0;
        let file = File::open(&self.path).unwrap();
        let reader = BufReader::new(file);

        let mut v = Vec::new();
        reader.lines().enumerate().for_each(|(i, l)|{
            let linha = l.unwrap();
            let fields: Vec<&str> = linha.split(";").collect();
            if fields.len()>4 {
                if "ultrablue" == fields[ACCOUNT]{
                    if  let Some(data) = parse_data(fields[DATE]){
                        if let Some(n) = parse_valor(fields[AMOUNT]){
                            v.push(Lancamento{
                                numero_linha : i as i32,
                                data: data,
                                valor: troca_sinal(n),
                                info: to_fixed_bytes(&linha)
                            });

                        }

                    }
                }
                
            }
        });
        v
    }
}
 
struct Excel{
    path: String,
    book: Workbook
}
impl Excel{
    pub fn new(path: &str)-> Excel{
        let book = umya_spreadsheet::reader::xlsx::read(path).unwrap();
        return Excel{
            path:path.to_string(),
            book: book
        }
    }
    pub fn list(&self)->Vec<Lancamento>{
        const DATA_COLUMA:u32= 2;
        const INFO_COLUMA:u32= 3;
        const VALOR_COLUNA:u32= 5;
        let mut v = Vec::new();
        if let Ok(sheet) = self.book.sheet(0){
            let (_, max_row) = sheet.highest_column_and_row();

            for row in 1..=max_row {
                let data_str = sheet.value((DATA_COLUMA, row));
                let valor_str  =sheet.value((VALOR_COLUNA, row));
                let info_str = sheet.value((INFO_COLUMA,row));
                if let  Some(data) = parse_excel_data(&data_str){
                    if let  Some(valor) = parse_valor(&valor_str){
                        v.push(Lancamento{
                            numero_linha : row as i32,
                            data : data,
                            valor :valor, 
                            info: to_fixed_bytes(&format!("{data_str};{info_str}"))
                        });

                    }
                }
            }
        }
        v
    }
    pub fn codigo_tuple(codigo : &Codigo )->(&str,&str){
        match codigo{
                    Codigo::Exato(msg) => ( umya_spreadsheet::Color::COLOR_GREEN_STR,msg.as_str()),
                    Codigo::Centavos(msg) => ( umya_spreadsheet::Color::COLOR_BLUE_STR,msg.as_str()),
                    Codigo::DataProxima(msg) =>  (umya_spreadsheet::Color::COLOR_DARKBLUE_STR,msg.as_str()),
                    Codigo::DataDiferente(msg) =>  (umya_spreadsheet::Color::COLOR_DARKYELLOW_STR,msg.as_str()),
                    Codigo::NaoEncontradoCvs(msg) => (umya_spreadsheet::Color::COLOR_RED_STR,msg.as_str()),
                    Codigo::NaoEncontradoExcel(msg) => (umya_spreadsheet::Color::COLOR_DARKGREEN_STR,msg.as_str()),
                }
    }
    pub fn change(&mut self, recon: &Vec<ItemReconciliado>, excel: &Vec<Lancamento>, csv: &Vec<Lancamento>)->&mut Self{
        if let Ok(work) = self.book.sheet_mut(0){
            recon.iter().for_each(|r|{
                let cor_msg = Self::codigo_tuple(&r.codigo);
                if r.excel > 0{
                    work.style_mut((2, r.excel as u32)).set_background_color(cor_msg.0);
                    work.cell_mut((1, r.excel as u32)).set_value(cor_msg.1);
                }
            });
        }
        let new_work = self.book.new_sheet("csv").unwrap();
        Self::csv_worksheet(recon, excel, csv, new_work);
        self
    }
    pub fn csv_worksheet(recon: &Vec<ItemReconciliado>, excel: &Vec<Lancamento>, csv: &Vec<Lancamento>, work: &mut Worksheet){
        csv.iter().enumerate().for_each(|(i,c)|{
            let fim = c.info.iter().position(|&b| b == 0).unwrap_or(c.info.len());
            let txt = std::str::from_utf8(&c.info[..fim]).unwrap().trim();
            let pos = i  as u32 + 1;
            work.cell_mut((3, pos)).set_value(txt);
            if let Some(r) = recon.iter().find(|r| r.csv == c.numero_linha){
                let cor_msg = Self::codigo_tuple(&r.codigo);
                work.style_mut((2, pos)).set_background_color(cor_msg.0);
                work.cell_mut((1, pos)).set_value(cor_msg.1);
            }
        });
    }
    pub fn adicionar_sufixo(&self, nome: &str, sufixo: &str) -> String {
        match nome.rsplit_once('.') {
            Some((base, ext)) => format!("{}{}.{}", base, sufixo, ext),
            None => format!("{}{}", nome, sufixo), // Caso o arquivo não tenha ponto/extensão
        }
    }
    pub fn save(&mut self)->&mut Self {
        let nova_path =  self.adicionar_sufixo(&self.path,&"back");
        umya_spreadsheet::writer::xlsx::write(&self.book, Path::new(&nova_path));
        self
    }
}
const CENTAVOS_DIFERENCA: f32 = 0.1;
struct ItemReconciliado{
    csv: i32,
    excel: i32,
    codigo: Codigo,
}
fn doit(excel: &Vec<Lancamento>, csv:&Vec<Lancamento> ) -> Vec<ItemReconciliado>{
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
fn main() {
    let mut e= Excel::new("/tmp/btg.xlsx");
    let excel_list = e.list();
    // e.change().save();
    // excel_list.iter().for_each(|f| println!("{:?}",f));
    let csv = Csv::new("/tmp/fina.csv");
    let csv_list = csv.list();
    // csv_list.iter().for_each(|f| println!("{:?}", f));
    let vai = doit(&e.list(),&csv.list());
    e.change(&vai, &excel_list, &csv_list).save();
    // vai.iter().for_each(|e| println!("{}:{:?}",e.excel,e.codigo));
}

#[cfg(test)]
mod test {
    use chrono::{Datelike, NaiveDate, NaiveDateTime, Days};
    use crate::*;

    #[test]
    fn datas1() {
        assert_eq!(1417208409, NaiveDateTime::parse_from_str("2014-11-28 21:00:09", "%Y-%m-%d %H:%M:%S").unwrap().and_utc().timestamp());
        match NaiveDate::parse_from_str("22/06/2026", "%d/%m/%Y"){
            Ok(d) => {
                assert_eq!(2026,d.year());
                assert_eq!(22,d.day());
            }
            Err(s) => panic!("{s:?}")
        }
    }
    #[test]
    fn datas2() {
        assert!(parse_data("2026-10-02").is_some());
        assert!(parse_data("2026-13-02").is_none());
    }
    #[test]
    fn data_excel1() {
        assert!(parse_excel_data("45988").is_some());
        assert!(parse_excel_data("4598").is_none());
    }
    #[test]
    fn valor1() {
        assert_eq!(2.0,parse_valor("2").unwrap());
        assert_eq!(2.0,parse_valor("2,0").unwrap());
        assert_eq!(2.1,parse_valor("2,1").unwrap());
        assert_eq!(0.1,parse_valor("0,1").unwrap());
    }
    #[test]
    fn valor_negativo() {
        assert_eq!(-2.0,parse_valor("-2").unwrap());
        assert_eq!(-2.1,parse_valor("-2,1").unwrap());
    }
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
