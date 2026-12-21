use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContractPairKey")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContractPairKey", feature = "System+Runtime+Serialization+DataContractPairKey")]
    class DataContractPairKey: __il::Il2CppObject {
        fields {
            pub object1: __il::Gc<__il::Il2CppObject>,
            pub object2: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(object1: __il::Gc<__il::Il2CppObject>, object2: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(object1: __il::Gc<__il::Il2CppObject>, object2: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
