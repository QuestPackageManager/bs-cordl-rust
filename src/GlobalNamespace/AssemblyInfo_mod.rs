use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AssemblyInfo")]
cordl_type! {
    #[il2cpp("", "AssemblyInfo", feature = "AssemblyInfo")]
    class AssemblyInfo: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
