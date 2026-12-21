use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SceneShaderWarmup")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SceneShaderWarmup", feature = "BGLib+UnityExtension+SceneShaderWarmup")]
    class SceneShaderWarmup: __il::Il2CppObject {
        types {
            #[cfg(feature = "BGLib+UnityExtension+SceneShaderWarmup+LogLevel")]
            pub LogLevel = crate::BGLib::UnityExtension::SceneShaderWarmup_LogLevel;
        }
        methods {
            static fn Initialize();
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            static fn WarmupShaders() -> __il::Gc<crate::System::Collections::IEnumerator>;
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SceneShaderWarmup+LogLevel")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SceneShaderWarmup/LogLevel")]
    enum SceneShaderWarmup_LogLevel: i32 {
        Error = 0i32,
        Info = 2i32,
        Summary = 1i32,
        Verbose = 3i32,
    }
}
