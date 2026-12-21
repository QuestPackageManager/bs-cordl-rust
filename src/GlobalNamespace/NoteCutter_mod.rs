use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutter")]
cordl_type! {
    #[il2cpp("", "NoteCutter", feature = "NoteCutter")]
    class NoteCutter: __il::Il2CppObject {
        fields {
            pub _colliders: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Collider>>>,
            pub _cuttableBySaberSortParams: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NoteCutter_CuttableBySaberSortParams>>>,
            pub _comparer: __il::Gc<crate::GlobalNamespace::NoteCutter_CuttableBySaberSortParamsComparer>,
        }
        consts {
            kMaxNumberOfColliders: i32 = 16i32;
        }
        types {
            #[cfg(feature = "NoteCutter+CuttableBySaberSortParams")]
            pub CuttableBySaberSortParams = crate::GlobalNamespace::NoteCutter_CuttableBySaberSortParams;
            #[cfg(feature = "NoteCutter+CuttableBySaberSortParamsComparer")]
            pub CuttableBySaberSortParamsComparer = crate::GlobalNamespace::NoteCutter_CuttableBySaberSortParamsComparer;
        }
        methods {
            inst fn Cut(saber: __il::Gc<crate::GlobalNamespace::Saber>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutter+CuttableBySaberSortParams")]
cordl_type! {
    #[il2cpp("", "NoteCutter/CuttableBySaberSortParams", feature = "NoteCutter+CuttableBySaberSortParams")]
    class NoteCutter_CuttableBySaberSortParams: __il::Il2CppObject {
        fields {
            pub cuttableBySaber: __il::Gc<crate::GlobalNamespace::CuttableBySaber>,
            pub distance: f32,
            pub pos: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutter+CuttableBySaberSortParamsComparer")]
cordl_type! {
    #[il2cpp("", "NoteCutter/CuttableBySaberSortParamsComparer", feature = "NoteCutter+CuttableBySaberSortParamsComparer")]
    class NoteCutter_CuttableBySaberSortParamsComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        methods {
            inst fn Compare(p0: __il::Gc<__il::Il2CppObject>, p1: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
