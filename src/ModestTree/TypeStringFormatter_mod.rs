use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+TypeStringFormatter")]
cordl_type! {
    #[il2cpp("ModestTree", "TypeStringFormatter", feature = "ModestTree+TypeStringFormatter")]
    class TypeStringFormatter: __il::Il2CppObject {
        methods {
            static fn GetCSharpTypeName(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn NoDomainReloadInit();
            static fn PrettyName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn PrettyNameInternal(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
