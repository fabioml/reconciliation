
use chrono::NaiveDate;

#[derive(PartialEq,Debug)]
pub enum Codigo{
    Exato(String),
    Centavos(String),
    DataProxima(String),
    DataDiferente(String),
    NaoEncontradoCvs(String),
    NaoEncontradoExcel(String)
}
#[derive(Clone,Debug)]
pub struct Lancamento{
    pub numero_linha: i32,
    pub data: NaiveDate,
    pub valor: f32,
    pub info: [u8;128],
}

pub struct ItemReconciliado{
    pub csv: i32,
    pub excel: i32,
    pub codigo: Codigo,
}


