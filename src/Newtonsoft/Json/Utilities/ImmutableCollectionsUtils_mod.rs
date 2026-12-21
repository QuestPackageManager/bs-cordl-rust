use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ImmutableCollectionsUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ImmutableCollectionsUtils", feature = "Newtonsoft+Json+Utilities+ImmutableCollectionsUtils")]
    class ImmutableCollectionsUtils: __il::Il2CppObject {
        consts {
            ImmutableArrayGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableArray`1";
            ImmutableArrayTypeName: &'static str = "System.Collections.Immutable.ImmutableArray";
            ImmutableDictionaryGenericInterfaceTypeName: &'static str = "System.Collections.Immutable.IImmutableDictionary`2";
            ImmutableDictionaryGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableDictionary`2";
            ImmutableDictionaryTypeName: &'static str = "System.Collections.Immutable.ImmutableDictionary";
            ImmutableHashSetGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableHashSet`1";
            ImmutableHashSetTypeName: &'static str = "System.Collections.Immutable.ImmutableHashSet";
            ImmutableListGenericInterfaceTypeName: &'static str = "System.Collections.Immutable.IImmutableList`1";
            ImmutableListGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableList`1";
            ImmutableListTypeName: &'static str = "System.Collections.Immutable.ImmutableList";
            ImmutableQueueGenericInterfaceTypeName: &'static str = "System.Collections.Immutable.IImmutableQueue`1";
            ImmutableQueueGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableQueue`1";
            ImmutableQueueTypeName: &'static str = "System.Collections.Immutable.ImmutableQueue";
            ImmutableSetGenericInterfaceTypeName: &'static str = "System.Collections.Immutable.IImmutableSet`1";
            ImmutableSortedDictionaryGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableSortedDictionary`2";
            ImmutableSortedDictionaryTypeName: &'static str = "System.Collections.Immutable.ImmutableSortedDictionary";
            ImmutableSortedSetGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableSortedSet`1";
            ImmutableSortedSetTypeName: &'static str = "System.Collections.Immutable.ImmutableSortedSet";
            ImmutableStackGenericInterfaceTypeName: &'static str = "System.Collections.Immutable.IImmutableStack`1";
            ImmutableStackGenericTypeName: &'static str = "System.Collections.Immutable.ImmutableStack`1";
            ImmutableStackTypeName: &'static str = "System.Collections.Immutable.ImmutableStack";
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+ImmutableCollectionsUtils+ImmutableCollectionTypeInfo")]
            pub ImmutableCollectionTypeInfo = crate::Newtonsoft::Json::Utilities::ImmutableCollectionsUtils_ImmutableCollectionTypeInfo;
        }
        methods {
            static fn TryBuildImmutableForArrayContract(underlyingType: __il::Gc<crate::System::Type>, collectionItemType: __il::Gc<crate::System::Type>, createdType: __il::ByRefMut<__il::Gc<crate::System::Type>>, parameterizedCreator: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>>) -> bool;
            static fn TryBuildImmutableForDictionaryContract(underlyingType: __il::Gc<crate::System::Type>, keyItemType: __il::Gc<crate::System::Type>, valueItemType: __il::Gc<crate::System::Type>, createdType: __il::ByRefMut<__il::Gc<crate::System::Type>>, parameterizedCreator: __il::ByRefMut<__il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>>) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+Utilities+ImmutableCollectionsUtils+ImmutableCollectionTypeInfo"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ImmutableCollectionsUtils/ImmutableCollectionTypeInfo", feature = "Newtonsoft+Json+Utilities+ImmutableCollectionsUtils+ImmutableCollectionTypeInfo")]
    class ImmutableCollectionsUtils_ImmutableCollectionTypeInfo: __il::Il2CppObject {
        fields {
            pub _ContractTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CreatedTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _BuilderTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(contractTypeName: __il::Gc<__il::Il2CppString>, createdTypeName: __il::Gc<__il::Il2CppString>, builderTypeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(contractTypeName: __il::Gc<__il::Il2CppString>, createdTypeName: __il::Gc<__il::Il2CppString>, builderTypeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BuilderTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ContractTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CreatedTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BuilderTypeName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ContractTypeName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CreatedTypeName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
