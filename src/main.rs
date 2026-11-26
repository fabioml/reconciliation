use reconciliation::*;

use excel::Excel;
use csv::Csv;
use control::doit;

fn main() {
    let mut e= Excel::new("/tmp/btg.xlsx");
    // let mut e= Excel::new("/tmp/btg.xlsx");
    let csv = Csv::new("/tmp/fina.csv");
    let csv_list = csv.list();
    let vai = doit(&e.list(),&csv.list());
    e.change(&vai, &csv_list).save();
}
