use core::f32;
use chrono::{NaiveDate, Duration, Days};
use regex::Regex;
mod control;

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
mod csv;
use crate::csv::Csv;
mod excel;
use excel::Excel;
mod model;
use model::{Lancamento,Codigo,ItemReconciliado};

const CENTAVOS_DIFERENCA: f32 = 0.1;
fn main() {
    let mut e= Excel::new("/tmp/btg.xlsx");
    // let mut e= Excel::new("/tmp/btg.xlsx");
    let csv = Csv::new("/tmp/fina.csv");
    let csv_list = csv.list();
    let vai = control::doit(&e.list(),&csv.list());
    e.change(&vai, &csv_list).save();
}

#[cfg(test)]
mod test {
    use chrono::{Datelike, NaiveDate, NaiveDateTime};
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
}
