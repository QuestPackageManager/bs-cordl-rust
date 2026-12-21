use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogDataEntry"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.ResourceLocators", "ContentCatalogDataEntry", feature = "UnityEngine+AddressableAssets+ResourceLocators+ContentCatalogDataEntry")]
    class ContentCatalogDataEntry: __il::Il2CppObject {
        fields {
            pub _InternalId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Provider_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Keys_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
            pub _Dependencies_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
            pub _Data_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _ResourceType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, internalId: __il::Gc<__il::Il2CppString>, provider: __il::Gc<__il::Il2CppString>, keys: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>, dependencies: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>, extraData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, internalId: __il::Gc<__il::Il2CppString>, provider: __il::Gc<__il::Il2CppString>, keys: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>, dependencies: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>, extraData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Dependencies() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_InternalId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Provider() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ResourceType() -> __il::Gc<crate::System::Type>;
            inst fn set_Data(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Dependencies(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_InternalId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Keys(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_Provider(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ResourceType(value: __il::Gc<crate::System::Type>);
        }
    }
}
