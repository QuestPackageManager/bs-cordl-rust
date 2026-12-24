use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SafeAreaRectChecker")]
cordl_type! {
    #[il2cpp("", "SafeAreaRectChecker", feature = "SafeAreaRectChecker")]
    class SafeAreaRectChecker: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _minAngleX: f32,
            pub _maxAngleX: f32,
            pub _minAngleY: f32,
            pub _maxAngleY: f32,
            pub _activeObjectWhenInsideSafeArea: __il::Gc<crate::UnityEngine::GameObject>,
            pub _activeObjectWhenNotInsideSafeArea: __il::Gc<crate::UnityEngine::GameObject>,
            pub _rectTransformToCheck: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>,
            pub _initData: __il::Gc<crate::GlobalNamespace::SafeAreaRectChecker_InitData>,
        }
        types {
            #[cfg(feature = "SafeAreaRectChecker+InitData")]
            pub InitData = crate::GlobalNamespace::SafeAreaRectChecker_InitData;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SafeAreaRectChecker+InitData")]
cordl_type! {
    #[il2cpp("", "SafeAreaRectChecker/InitData", feature = "SafeAreaRectChecker+InitData")]
    class SafeAreaRectChecker_InitData: __il::Il2CppObject {
        fields {
            pub checkingEnabled: bool,
        }
        methods {
            ctor fn New(checkingEnabled: bool);
            inst fn _ctor(checkingEnabled: bool) = ".ctor";
        }
    }
}
