use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ICloneable")]
cordl_type! {
    #[il2cpp("System", "ICloneable", feature = "System+ICloneable")]
    interface ICloneable, contract = ICloneable_Methods {
        methods {
            virtual(0) fn Clone() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
