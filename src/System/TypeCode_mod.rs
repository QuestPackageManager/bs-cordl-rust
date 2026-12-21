use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeCode")]
cordl_type! {
    #[il2cpp("System", "TypeCode")]
    enum TypeCode: i32 {
        Boolean = 3i32,
        Byte = 6i32,
        Char = 4i32,
        DBNull = 2i32,
        DateTime = 16i32,
        Decimal = 15i32,
        Double = 14i32,
        Empty = 0i32,
        Int16 = 7i32,
        Int32 = 9i32,
        Int64 = 11i32,
        Object = 1i32,
        SByte = 5i32,
        Single = 13i32,
        String = 18i32,
        UInt16 = 8i32,
        UInt32 = 10i32,
        UInt64 = 12i32,
    }
}
