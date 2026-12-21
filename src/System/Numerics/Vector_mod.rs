use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+Vector")]
cordl_type! {
    #[il2cpp("System.Numerics", "Vector", feature = "System+Numerics+Vector")]
    class Vector: __il::Il2CppObject {
        methods {
            static fn AsVectorUInt64<T>(value: crate::System::Numerics::Vector_1<T>) -> crate::System::Numerics::Vector_1<u64>;
            static fn Equals<T>(left: crate::System::Numerics::Vector_1<T>, right: crate::System::Numerics::Vector_1<T>) -> crate::System::Numerics::Vector_1<T>;
            static fn get_IsHardwareAccelerated() -> bool;
        }
    }
}
