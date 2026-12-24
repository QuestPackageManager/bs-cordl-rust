use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+PrimitiveArray")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "PrimitiveArray", feature = "System+Runtime+Serialization+Formatters+Binary+PrimitiveArray")]
    class PrimitiveArray: __il::Il2CppObject {
        fields {
            pub code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub booleanA: __il::Gc<__il::Il2CppArray<bool>>,
            pub charA: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub doubleA: __il::Gc<__il::Il2CppArray<f64>>,
            pub int16A: __il::Gc<__il::Il2CppArray<i16>>,
            pub int32A: __il::Gc<__il::Il2CppArray<i32>>,
            pub int64A: __il::Gc<__il::Il2CppArray<i64>>,
            pub sbyteA: __il::Gc<__il::Il2CppArray<i8>>,
            pub singleA: __il::Gc<__il::Il2CppArray<f32>>,
            pub uint16A: __il::Gc<__il::Il2CppArray<u16>>,
            pub uint32A: __il::Gc<__il::Il2CppArray<u32>>,
            pub uint64A: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            inst fn Init(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, array: __il::Gc<crate::System::Array>);
            ctor fn New(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, array: __il::Gc<crate::System::Array>);
            inst fn SetValue(value: __il::Gc<__il::Il2CppString>, index: i32);
            inst fn _ctor(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, array: __il::Gc<crate::System::Array>) = ".ctor";
        }
    }
}
