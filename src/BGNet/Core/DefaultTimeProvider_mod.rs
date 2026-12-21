use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+DefaultTimeProvider")]
cordl_type! {
    #[il2cpp("BGNet.Core", "DefaultTimeProvider", feature = "BGNet+Core+DefaultTimeProvider")]
    class DefaultTimeProvider: __il::Il2CppObject {
        methods {
            static fn get_instance() -> __il::Gc<crate::BGNet::Core::ITimeProvider>;
        }
    }
}
