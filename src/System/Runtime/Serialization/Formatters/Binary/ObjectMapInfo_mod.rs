use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectMapInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectMapInfo", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectMapInfo")]
    class ObjectMapInfo: __il::Il2CppObject {
        fields {
            pub objectId: i32,
            pub numMembers: i32,
            pub memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New(objectId: i32, numMembers: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(objectId: i32, numMembers: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn isCompatible(numMembers: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
        }
    }
}
