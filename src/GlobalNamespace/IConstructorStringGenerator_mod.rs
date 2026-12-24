use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConstructorStringGenerator")]
cordl_type! {
    #[il2cpp("", "IConstructorStringGenerator", feature = "IConstructorStringGenerator")]
    interface IConstructorStringGenerator, contract = IConstructorStringGenerator_Methods {
        methods {
            virtual(0) fn ToConstructorString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
