//data.rs is the data loader for the backtesting engine
//it turns raw csv text into a structured data
#[derive(Debug, Clone)] //{:?}, clone:duplicates; generates trait implementationss for a structs
pub struct Candle {
    //single day's data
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
    //reads and converts the csv
    let read = std::fs::read_to_string(path); //fs- file system, handles files in std; opens the file at path and reads text
    let contents = match read {
        Ok(contents) => contents,
        Err(e) => return Err(DataError::Error(e)), //E - represents the type of error that will be returned a failure case
    };

    let mut candles = Vec::new(); //to hold parsed rows
    for line in contents.lines().skip(1) {
        //it skips the first header row
        if line.trim().is_empty() {
            continue;
        } //skip empty lines
        let (date, price) = match line.split_once(',') {
            //tries to split the text in half and gives back either Some pair or None
            Some((d, p)) => (d, p),
            None => return Err(DataError::Malformed(line.to_string())), //so it can store the bad line
        };

        let price = match price.trim().parse::<f64>() {
            //that removes extra spacess and tries to convert text into a number
            Ok(p) => p,
            Err(e) => return Err(DataError::ParseFloatError(e)),
        };

        let candle = Candle {
            date: date.trim().to_string(), //strips any extra spaces and converts it into the string the struct needs; date was calling for &str - a borrowed string slice, while Candle expected String
            close: price,
        };
        candles.push(candle);
    }
    Ok(candles)
}
