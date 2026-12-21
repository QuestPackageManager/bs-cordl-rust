use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScriptingUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScriptingUtility", feature = "UnityEngine+ScriptingUtility")]
    class ScriptingUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ScriptingUtility+TestClass")]
            pub TestClass = crate::UnityEngine::ScriptingUtility_TestClass;
        }
        methods {
            static fn IsManagedCodeWorking() -> bool;
            static fn SetupCallbacks(p: crate::System::IntPtr);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ScriptingUtility+TestClass")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScriptingUtility/TestClass", feature = "UnityEngine+ScriptingUtility+TestClass")]
    struct ScriptingUtility_TestClass {
        fields {
            pub value: i32,
        }
    }
}
