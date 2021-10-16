use clap::ArgEnum;

#[derive(ArgEnum, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum CompressionFormat {
    ASTC_4x4,
    ASTC_6x6,
    BC1,
    BC3,
    ETC1,
    ETC2,
}
