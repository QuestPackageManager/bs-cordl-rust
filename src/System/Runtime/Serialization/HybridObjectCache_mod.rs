use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+HybridObjectCache")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "HybridObjectCache", feature = "System+Runtime+Serialization+HybridObjectCache")]
    class HybridObjectCache: __il::Il2CppObject {
        fields {
            pub objectDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
            pub referencedObjectDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Add(id: __il::Gc<__il::Il2CppString>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn GetObject(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn IsObjectReferenced(id: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn Remove(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
