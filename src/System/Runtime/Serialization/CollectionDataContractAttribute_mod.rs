use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CollectionDataContractAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataContractAttribute", feature = "System+Runtime+Serialization+CollectionDataContractAttribute")]
    class CollectionDataContractAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub itemName: __il::Gc<__il::Il2CppString>,
            pub keyName: __il::Gc<__il::Il2CppString>,
            pub valueName: __il::Gc<__il::Il2CppString>,
            pub isReference: bool,
            pub isNameSetExplicitly: bool,
            pub isNamespaceSetExplicitly: bool,
            pub isItemNameSetExplicitly: bool,
            pub isKeyNameSetExplicitly: bool,
            pub isValueNameSetExplicitly: bool,
        }
        methods {
            inst fn get_IsItemNameSetExplicitly() -> bool;
            inst fn get_IsKeyNameSetExplicitly() -> bool;
            inst fn get_IsNameSetExplicitly() -> bool;
            inst fn get_IsNamespaceSetExplicitly() -> bool;
            inst fn get_IsReference() -> bool;
            inst fn get_IsValueNameSetExplicitly() -> bool;
            inst fn get_ItemName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
