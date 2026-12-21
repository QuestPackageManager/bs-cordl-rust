use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+IdentityNotMappedException")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "IdentityNotMappedException", feature = "System+Security+Principal+IdentityNotMappedException")]
    class IdentityNotMappedException: crate::System::SystemException {
        methods {
            virtual(10) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
