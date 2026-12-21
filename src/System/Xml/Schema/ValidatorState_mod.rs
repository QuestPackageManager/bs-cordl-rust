use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ValidatorState")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ValidatorState")]
    enum ValidatorState: i32 {
        Attribute = 5i32,
        Element = 4i32,
        EndElement = 9i32,
        EndOfAttributes = 6i32,
        Finish = 11i32,
        None = 0i32,
        SkipToEndElement = 10i32,
        Start = 1i32,
        Text = 7i32,
        TopLevelAttribute = 2i32,
        TopLevelTextOrWS = 3i32,
        Whitespace = 8i32,
    }
}
