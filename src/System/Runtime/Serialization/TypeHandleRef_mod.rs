use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TypeHandleRef")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TypeHandleRef", feature = "System+Runtime+Serialization+TypeHandleRef")]
    class TypeHandleRef: __il::Il2CppObject {
        fields {
            pub value: crate::System::RuntimeTypeHandle,
        }
        methods {
            ctor fn New_0();
            ctor fn New_RuntimeTypeHandle1(value: crate::System::RuntimeTypeHandle);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RuntimeTypeHandle1(value: crate::System::RuntimeTypeHandle) = ".ctor";
            inst fn get_Value() -> crate::System::RuntimeTypeHandle;
            inst fn set_Value(value: crate::System::RuntimeTypeHandle);
        }
    }
}
