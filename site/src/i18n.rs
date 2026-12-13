#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    En,
    Fr,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Twins {
    pub en: &'static str,
    pub fr: &'static str,
}
