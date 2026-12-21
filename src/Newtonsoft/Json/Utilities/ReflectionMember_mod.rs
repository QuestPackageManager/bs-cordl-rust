use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ReflectionMember")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ReflectionMember", feature = "Newtonsoft+Json+Utilities+ReflectionMember")]
    class ReflectionMember: __il::Il2CppObject {
        fields {
            pub _MemberType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Getter_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _Setter_k__BackingField: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Getter() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_MemberType() -> __il::Gc<crate::System::Type>;
            inst fn get_Setter() -> __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn set_Getter(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_MemberType(value: __il::Gc<crate::System::Type>);
            inst fn set_Setter(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
        }
    }
}
