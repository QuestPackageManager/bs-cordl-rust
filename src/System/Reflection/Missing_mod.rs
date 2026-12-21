use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Missing")]
cordl_type! {
    #[il2cpp("System.Reflection", "Missing", feature = "System+Reflection+Missing")]
    class Missing: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            ctor fn New();
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor() = ".ctor";
        }
    }
}
