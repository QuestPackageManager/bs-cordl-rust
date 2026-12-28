use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceTypeCode")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceTypeCode")]
    enum ResourceTypeCode: i32 {
        Null = 0i32,
        String = 1i32,
        Boolean = 2i32,
        Char = 3i32,
        Byte = 4i32,
        SByte = 5i32,
        Int16 = 6i32,
        UInt16 = 7i32,
        Int32 = 8i32,
        UInt32 = 9i32,
        Int64 = 10i32,
        UInt64 = 11i32,
        Single = 12i32,
        Double = 13i32,
        Decimal = 14i32,
        DateTime = 15i32,
        LastPrimitive = 16i32,
        ByteArray = 32i32,
        Stream = 33i32,
        StartOfUserTypes = 64i32,
        ;
        TimeSpan = LastPrimitive,
    }
}
