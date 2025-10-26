use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    Jar,        // if (जर)
    Tar,        // then/else (तर)
    Naahi,      // not (नाही) - for negation
    Aani,       // and (आणि)
    Kiva,       // or (किंवा)
    Kar,        // do/execute (कर)
    Bol,        // print/say (बोल)
    Aikna,      // input/listen (ऐकणे)
    Samajh,     // variable declaration (समज/let)
    Kaarya,     // function/work (कार्य)
    Dya,        // return/give (द्या)
    Prati,      // for each/towards (प्रति)
    Paasun,     // from (पासून)
    Paryant,    // while/until (पर्यंत)
    Yaadi,      // list/array (यादी)
    Nakasha,    // map/dictionary (नकाशा)
    Madhye,     // in (मध्ये - for "prati i madhye range")
    
    // Types
    Puranaank,  // integer
    Ardhaank,   // float
    Satya,      // true
    Asatya,     // false
    Akshar,     // string type (अक्षर - text/characters)
    
    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    True,
    False,
    
    // Identifiers
    Identifier(String),
    
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    
    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    Semicolon,
    DotDot,         // .. - range operator
    Pipe,           // | - alternative line terminator
    DoublePipe,     // || - alternative line terminator
    
    // Special
    Newline,
    Eof,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Integer(n) => write!(f, "{}", n),
            Token::Float(n) => write!(f, "{}", n),
            Token::String(s) => write!(f, "\"{}\"", s),
            Token::Identifier(s) => write!(f, "{}", s),
            _ => write!(f, "{:?}", self),
        }
    }
}

impl Token {
    pub fn lookup_keyword(word: &str) -> Option<Token> {
        match word {
            "jar" => Some(Token::Jar),
            "tar" => Some(Token::Tar),
            "naahi" => Some(Token::Naahi),
            "aani" => Some(Token::Aani),
            "kiva" => Some(Token::Kiva),
            "kar" => Some(Token::Kar),
            "bol" => Some(Token::Bol),
            "aikna" => Some(Token::Aikna),
            "samajh" => Some(Token::Samajh),
            "kaarya" => Some(Token::Kaarya),
            "dya" => Some(Token::Dya),
            "prati" => Some(Token::Prati),
            "paasun" => Some(Token::Paasun),
            "madhye" => Some(Token::Madhye),
            "paryant" => Some(Token::Paryant),
            "yaadi" => Some(Token::Yaadi),
            "nakasha" => Some(Token::Nakasha),
            "puranaank" => Some(Token::Puranaank),
            "ardhaank" => Some(Token::Ardhaank),
            "satya" => Some(Token::Satya),
            "asatya" => Some(Token::Asatya),
            "akshar" => Some(Token::Akshar),
            _ => None,
        }
    }
}
