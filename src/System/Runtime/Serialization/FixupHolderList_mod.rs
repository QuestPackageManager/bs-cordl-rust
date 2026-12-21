use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+FixupHolderList")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "FixupHolderList", feature = "System+Runtime+Serialization+FixupHolderList")]
    class FixupHolderList: __il::Il2CppObject {
        fields {
            pub m_values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::FixupHolder>>>,
            pub m_count: i32,
        }
        methods {
            virtual(4) fn Add(fixup: __il::Gc<crate::System::Runtime::Serialization::FixupHolder>);
            inst fn EnlargeArray();
            ctor fn New_0();
            ctor fn New_i32_1(startingSize: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(startingSize: i32) = ".ctor";
        }
    }
}
