use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+RethrowException")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RethrowException", feature = "System+Linq+Expressions+Interpreter+RethrowException")]
    class RethrowException: crate::System::Exception {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
