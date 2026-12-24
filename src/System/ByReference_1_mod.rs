use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ByReference_1")]
cordl_type! {
    #[il2cpp("System", "ByReference`1", feature = "System+ByReference_1")]
    struct ByReference_1<T> {
        fields {
            pub _value: crate::System::IntPtr,
        }
        methods {
            inst fn _ctor(value: __il::ByRefMut<T>) = ".ctor";
            inst fn get_Value() -> T as __il::ByRefMut<T>;
        }
    }
}
