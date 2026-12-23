#[derive(Debug, Clone)] //{:?}, close:duplicates; generates trait interpretations for a structs
pub struct Candle {
    pub date: String,
    pub close: f64,
}

#[derive(Debug)] //lets print values using {:?} & same as up but for enum
pub enum DataError {
    Error(std::io::Error),                      //variant for file reading errors
    ParseFloatError(std::num::ParseFloatError), //variant for number parsing erros
    Malformed(String),                          //variant for malformed lines (like missing a comma)
}

pub fn load_candles(path: &str) -> Result<Vec<Candle>, DataError> {
    let read = std::fs::read_to_string(path); //fs- file system, handles files in std; opens the file at path and reads text
    let contents = match read {
        Ok(contents) => contents,
        Err(e) => return Err(DataError::Error(e)), //E - represents the type of error that will be returned a failure case
    };
    Ok(Vec::new()) //temporary placeholder, so Rust can see that function always returns a result 
}
