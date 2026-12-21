use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Empty")]
cordl_type! {
    #[il2cpp("System", "Empty", feature = "System+Empty")]
    class Empty: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
