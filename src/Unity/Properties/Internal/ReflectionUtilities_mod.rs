use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ReflectionUtilities")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ReflectionUtilities", feature = "Unity+Properties+Internal+ReflectionUtilities")]
    class ReflectionUtilities: __il::Il2CppObject {
        methods {
            static fn SanitizeMemberName(info: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
