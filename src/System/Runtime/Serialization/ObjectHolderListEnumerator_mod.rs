use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectHolderListEnumerator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectHolderListEnumerator", feature = "System+Runtime+Serialization+ObjectHolderListEnumerator")]
    class ObjectHolderListEnumerator: __il::Il2CppObject {
        fields {
            pub m_isFixupEnumerator: bool,
            pub m_list: __il::Gc<crate::System::Runtime::Serialization::ObjectHolderList>,
            pub m_startingVersion: i32,
            pub m_currPos: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Runtime::Serialization::ObjectHolderList>, isFixupEnumerator: bool);
            inst fn _ctor(list: __il::Gc<crate::System::Runtime::Serialization::ObjectHolderList>, isFixupEnumerator: bool) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>;
        }
    }
}
