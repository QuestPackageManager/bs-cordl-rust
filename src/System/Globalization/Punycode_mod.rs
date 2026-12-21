use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+Punycode")]
cordl_type! {
    #[il2cpp("System.Globalization", "Punycode", feature = "System+Globalization+Punycode")]
    class Punycode: crate::System::Globalization::Bootstring {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
