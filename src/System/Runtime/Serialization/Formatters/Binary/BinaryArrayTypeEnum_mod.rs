use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryArrayTypeEnum")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryArrayTypeEnum")]
    enum BinaryArrayTypeEnum: i32 {
        Jagged = 1i32,
        JaggedOffset = 4i32,
        Rectangular = 2i32,
        RectangularOffset = 5i32,
        Single = 0i32,
        SingleOffset = 3i32,
    }
}
