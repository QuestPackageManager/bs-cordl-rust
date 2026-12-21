use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+SerObjectInfoCache")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "SerObjectInfoCache", feature = "System+Runtime+Serialization+Formatters+Binary+SerObjectInfoCache")]
    class SerObjectInfoCache: __il::Il2CppObject {
        fields {
            pub fullTypeName: __il::Gc<__il::Il2CppString>,
            pub assemblyString: __il::Gc<__il::Il2CppString>,
            pub hasTypeForwardedFrom: bool,
            pub memberInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New_Il2CppString_Il2CppString__cordl_bool0(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, hasTypeForwardedFrom: bool);
            ctor fn New_Type1(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppString_Il2CppString__cordl_bool0(typeName: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, hasTypeForwardedFrom: bool) = ".ctor";
            inst fn _ctor_Type1(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
