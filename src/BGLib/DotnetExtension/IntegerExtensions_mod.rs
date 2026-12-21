use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+IntegerExtensions")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension", "IntegerExtensions", feature = "BGLib+DotnetExtension+IntegerExtensions")]
    class IntegerExtensions: __il::Il2CppObject {
        methods {
            static fn ToUInt(number: i32, uNumber: __il::ByRefMut<u32>, isNegative: __il::ByRefMut<bool>);
        }
    }
}
