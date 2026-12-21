use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryTypeEnum")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryTypeEnum")]
    enum BinaryTypeEnum: i32 {
        Object = 2i32,
        ObjectArray = 5i32,
        ObjectUrt = 3i32,
        ObjectUser = 4i32,
        Primitive = 0i32,
        PrimitiveArray = 7i32,
        String = 1i32,
        StringArray = 6i32,
    }
}
