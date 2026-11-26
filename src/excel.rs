use umya_spreadsheet::{self, Workbook, Worksheet};
use std::{path::Path};
use crate::utils::*;
use crate::entities::*;

pub struct Excel{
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
    pub fn change(&mut self, recon: &Vec<ItemReconciliado>, csv: &Vec<Lancamento>)->&mut Self{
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
        Self::csv_worksheet(recon,  csv, new_work);
        self
    }
    pub fn csv_worksheet(recon: &Vec<ItemReconciliado>, csv: &Vec<Lancamento>, work: &mut Worksheet){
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

