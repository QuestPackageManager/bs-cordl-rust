use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectTypeInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InjectTypeInfo", feature = "Zenject+InjectTypeInfo")]
    class InjectTypeInfo: __il::Il2CppObject {
        fields {
            pub Type: __il::Gc<crate::System::Type>,
            pub InjectMethods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMethodInfo>>>,
            pub InjectMembers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>>>,
            pub InjectConstructor: __il::Gc<crate::Zenject::InjectTypeInfo_InjectConstructorInfo>,
            pub _BaseTypeInfo_k__BackingField: __il::Gc<crate::Zenject::InjectTypeInfo>,
        }
        types {
            #[cfg(feature = "Zenject+InjectTypeInfo+InjectConstructorInfo")]
            pub InjectConstructorInfo = crate::Zenject::InjectTypeInfo_InjectConstructorInfo;
            #[cfg(feature = "Zenject+InjectTypeInfo+InjectMemberInfo")]
            pub InjectMemberInfo = crate::Zenject::InjectTypeInfo_InjectMemberInfo;
            #[cfg(feature = "Zenject+InjectTypeInfo+InjectMethodInfo")]
            pub InjectMethodInfo = crate::Zenject::InjectTypeInfo_InjectMethodInfo;
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, injectConstructor: __il::Gc<crate::Zenject::InjectTypeInfo_InjectConstructorInfo>, injectMethods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMethodInfo>>>, injectMembers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>>>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, injectConstructor: __il::Gc<crate::Zenject::InjectTypeInfo_InjectConstructorInfo>, injectMethods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMethodInfo>>>, injectMembers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>>>) = ".ctor";
            static fn _get_AllInjectables_b__0(x: __il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>) -> __il::Gc<crate::Zenject::InjectableInfo> = "<get_AllInjectables>b__0";
            static fn _get_AllInjectables_b__1(x: __il::Gc<crate::Zenject::InjectTypeInfo_InjectMethodInfo>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InjectableInfo>>> = "<get_AllInjectables>b__1";
            inst fn get_AllInjectables() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InjectableInfo>>>;
            inst fn get_BaseTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn set_BaseTypeInfo(value: __il::Gc<crate::Zenject::InjectTypeInfo>);
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+InjectTypeInfo+InjectConstructorInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InjectTypeInfo/InjectConstructorInfo", feature = "Zenject+InjectTypeInfo+InjectConstructorInfo")]
    class InjectTypeInfo_InjectConstructorInfo: __il::Il2CppObject {
        fields {
            pub Factory: __il::Gc<crate::Zenject::ZenFactoryMethod>,
            pub Parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>,
        }
        methods {
            ctor fn New(factory: __il::Gc<crate::Zenject::ZenFactoryMethod>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>);
            inst fn _ctor(factory: __il::Gc<crate::Zenject::ZenFactoryMethod>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+InjectTypeInfo+InjectMemberInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InjectTypeInfo/InjectMemberInfo", feature = "Zenject+InjectTypeInfo+InjectMemberInfo")]
    class InjectTypeInfo_InjectMemberInfo: __il::Il2CppObject {
        fields {
            pub Setter: __il::Gc<crate::Zenject::ZenMemberSetterMethod>,
            pub Info: __il::Gc<crate::Zenject::InjectableInfo>,
        }
        methods {
            ctor fn New(setter: __il::Gc<crate::Zenject::ZenMemberSetterMethod>, info: __il::Gc<crate::Zenject::InjectableInfo>);
            inst fn _ctor(setter: __il::Gc<crate::Zenject::ZenMemberSetterMethod>, info: __il::Gc<crate::Zenject::InjectableInfo>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+InjectTypeInfo+InjectMethodInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InjectTypeInfo/InjectMethodInfo", feature = "Zenject+InjectTypeInfo+InjectMethodInfo")]
    class InjectTypeInfo_InjectMethodInfo: __il::Il2CppObject {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Action: __il::Gc<crate::Zenject::ZenInjectMethod>,
            pub Parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>,
        }
        methods {
            ctor fn New(action: __il::Gc<crate::Zenject::ZenInjectMethod>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>, name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(action: __il::Gc<crate::Zenject::ZenInjectMethod>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::InjectableInfo>>>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
