use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SymbolsDictionary")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SymbolsDictionary", feature = "System+Xml+Schema+SymbolsDictionary")]
    class SymbolsDictionary: __il::Il2CppObject {
        fields {
            pub last: i32,
            pub names: __il::Gc<crate::System::Collections::Hashtable>,
            pub wildcards: __il::Gc<crate::System::Collections::Hashtable>,
            pub particles: __il::Gc<crate::System::Collections::ArrayList>,
            pub particleLast: __il::Gc<__il::Il2CppObject>,
            pub isUpaEnforced: bool,
        }
        methods {
            inst fn AddName(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, particle: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn AddNamespaceList(list: __il::Gc<crate::System::Xml::Schema::NamespaceList>, particle: __il::Gc<__il::Il2CppObject>, allowLocal: bool);
            inst fn AddWildcard(wildcard: __il::Gc<__il::Il2CppString>, particle: __il::Gc<__il::Il2CppObject>);
            inst fn Exists(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn GetNamespaceListSymbols(list: __il::Gc<crate::System::Xml::Schema::NamespaceList>) -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn GetParticle(symbol: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn NameOf(symbol: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsUpaEnforced() -> bool;
            inst fn get_Item(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> i32;
            inst fn set_IsUpaEnforced(value: bool);
        }
    }
}
