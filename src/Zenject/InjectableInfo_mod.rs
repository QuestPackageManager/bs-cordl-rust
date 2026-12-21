use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InjectableInfo", feature = "Zenject+InjectableInfo")]
    class InjectableInfo: __il::Il2CppObject {
        fields {
            pub Optional: bool,
            pub Identifier: __il::Gc<__il::Il2CppObject>,
            pub SourceType: crate::Zenject::InjectSources,
            pub MemberName: __il::Gc<__il::Il2CppString>,
            pub MemberType: __il::Gc<crate::System::Type>,
            pub DefaultValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(optional: bool, identifier: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>, memberType: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, sourceType: crate::Zenject::InjectSources);
            inst fn _ctor(optional: bool, identifier: __il::Gc<__il::Il2CppObject>, memberName: __il::Gc<__il::Il2CppString>, memberType: __il::Gc<crate::System::Type>, defaultValue: __il::Gc<__il::Il2CppObject>, sourceType: crate::Zenject::InjectSources) = ".ctor";
        }
    }
}
