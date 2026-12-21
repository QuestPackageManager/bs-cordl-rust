use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+OrdinalCaseSensitiveComparer")]
cordl_type! {
    #[il2cpp("System", "OrdinalCaseSensitiveComparer", feature = "System+OrdinalCaseSensitiveComparer")]
    class OrdinalCaseSensitiveComparer: crate::System::OrdinalComparer {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            virtual(10) fn Compare(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(11) fn Equals(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(12) fn GetHashCode(obj: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
