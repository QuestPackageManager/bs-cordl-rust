use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectHolderList")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectHolderList", feature = "System+Runtime+Serialization+ObjectHolderList")]
    class ObjectHolderList: __il::Il2CppObject {
        fields {
            pub m_values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::ObjectHolder>>>,
            pub m_count: i32,
        }
        methods {
            virtual(4) fn Add(value: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>);
            inst fn EnlargeArray();
            inst fn GetFixupEnumerator() -> __il::Gc<crate::System::Runtime::Serialization::ObjectHolderListEnumerator>;
            ctor fn New_0();
            ctor fn New_i32_1(startingSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(startingSize: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Version() -> i32;
        }
    }
}
