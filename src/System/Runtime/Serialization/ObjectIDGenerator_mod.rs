use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectIDGenerator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectIDGenerator", feature = "System+Runtime+Serialization+ObjectIDGenerator")]
    class ObjectIDGenerator: __il::Il2CppObject {
        fields {
            pub m_currentCount: i32,
            pub m_currentSize: i32,
            pub m_ids: __il::Gc<__il::Il2CppArray<i64>>,
            pub m_objs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn FindElement(obj: __il::Gc<__il::Il2CppObject>, found: __il::ByRefMut<bool>) -> i32;
            virtual(4) fn GetId(obj: __il::Gc<__il::Il2CppObject>, firstTime: __il::ByRefMut<bool>) -> i64;
            virtual(5) fn HasId(obj: __il::Gc<__il::Il2CppObject>, firstTime: __il::ByRefMut<bool>) -> i64;
            ctor fn New();
            inst fn Rehash();
            inst fn _ctor() = ".ctor";
        }
    }
}
