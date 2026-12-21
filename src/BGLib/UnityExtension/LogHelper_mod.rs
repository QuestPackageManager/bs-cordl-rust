use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+LogHelper")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "LogHelper", feature = "BGLib+UnityExtension+LogHelper")]
    class LogHelper: __il::Il2CppObject {
        methods {
            static fn LogBuildOnly_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogBuildOnly";
            static fn LogBuildOnly_Object1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::UnityEngine::Object>) = "LogBuildOnly";
        }
    }
}
