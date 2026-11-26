
use std::{fs::File, io::{BufRead, BufReader}, path::Path};
use crate::utils::*;
use crate::entities::*;

pub struct Csv{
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

#[cfg(test)]
mod test {
}
