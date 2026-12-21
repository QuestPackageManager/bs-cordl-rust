use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ReflectionOnlyType")]
cordl_type! {
    #[il2cpp("System", "ReflectionOnlyType", feature = "System+ReflectionOnlyType")]
    class ReflectionOnlyType: crate::System::RuntimeType {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(114) fn get_TypeHandle() -> crate::System::RuntimeTypeHandle;
        }
    }
}
