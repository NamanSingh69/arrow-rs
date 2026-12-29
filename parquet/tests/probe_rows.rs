use bytes::Bytes;
use parquet::file::reader::{FileReader, SerializedFileReader};
#[test]
fn probe_rows() {
    let file = Bytes::from_static(include_bytes!("arrow_reader/pages-without-rows.parquet"));
    let reader = SerializedFileReader::new(file).unwrap();
    println!("PROBE rows in metadata {}", reader.metadata().file_metadata().num_rows());
    for (i, row) in reader.get_row_iter(None).unwrap().enumerate() {
        println!("PROBE {i} {:?}", row.map(|r| r.to_string()));
    }
}
