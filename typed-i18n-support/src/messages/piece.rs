use crate::messages::param_type::ParamType;

#[derive(Debug)]
pub(crate) enum Piece<'a> {
    Param(&'a str, ParamType),
    Text(&'a str),
}
