//! Primitive types used by the Daku API

use core::fmt;

/// Unspecified raw data
#[derive(Copy, Clone)]
#[repr(C)]
pub union Data {
    addr: Addr,
    size: Size,
    word: Word,
    half: Half,
    byte: Byte,
    nybl: Nybl,
    bool: Bool,
    real: Real,
}

impl fmt::Debug for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Safety: This is safe because `Data` is always initialized
        let size = unsafe { self.size };

        fmt::UpperHex::fmt(&size.0, f)
    }
}

macro_rules! data {
    (
        $type:ident,
        $subtype:ident,
        $field:ident,
        $primitive:ty,
        $doc:literal
        $(,)?
    ) => {
        #[doc = $doc]
        #[derive(Copy, Clone)]
        #[repr(transparent)]
        pub struct $type($primitive);

        impl fmt::Debug for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <$primitive as fmt::Debug>::fmt(&self.0, f)
            }
        }

        impl From<$type> for $primitive {
            fn from($type(value): $type) -> $primitive {
                value
            }
        }

        impl From<$primitive> for $type {
            fn from(value: $primitive) -> $type {
                $type(value)
            }
        }

        #[doc = "Raw [`Data`] interpreted as [`"]
        #[doc = stringify!($type)]
        #[doc = "`]"]
        #[derive(Copy, Clone)]
        #[repr(transparent)]
        pub struct $subtype(Data);

        impl fmt::Debug for $subtype {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <$type as fmt::Debug>::fmt(&$type::from(*self), f)
            }
        }

        impl From<$subtype> for Data {
            fn from($subtype(data): $subtype) -> Self {
                data
            }
        }

        impl From<Data> for $subtype {
            fn from(data: Data) -> Self {
                Self(data)
            }
        }

        impl From<$subtype> for $type {
            fn from($subtype(data): $subtype) -> Self {
                // Safety: This is safe because `Data` is always initialized
                unsafe { data.$field }
            }
        }

        impl From<$type> for $subtype {
            fn from($field: $type) -> Self {
                // Always initialize full data to zero before setting value
                let mut data = Data { size: Size(0usize) };

                data.$field = $field;
                Self(data)
            }
        }
    };
}

data!(
    Addr,
    AddrData,
    addr,
    *mut (),
    "Memory address",
);
data!(
    Size,
    SizeData,
    size,
    usize,
    "Address-sized signed or unsigned integer",
);
data!(
    Word,
    WordData,
    word,
    u32,
    "32-bit signed or unsigned integer",
);
data!(
    Half,
    HalfData,
    half,
    u16,
    "16-bit signed or unsigned integer",
);
data!(
    Byte,
    ByteData,
    byte,
    u8,
    "8-bit signed or unsigned integer",
);
data!(
    Nybl,
    NyblData,
    nybl,
    u8,
    "4-bit signed or unsigned integer",
);
data!(
    Bool,
    BoolData,
    bool,
    bool,
    "1-bit signed or unsigned integer",
);
data!(
    Real,
    RealData,
    real,
    f32,
    "32-bit floating point",
);
