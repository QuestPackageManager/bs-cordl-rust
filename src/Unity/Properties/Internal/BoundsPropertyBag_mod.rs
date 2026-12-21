use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsPropertyBag", feature = "Unity+Properties+Internal+BoundsPropertyBag")]
    class BoundsPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Bounds> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+BoundsPropertyBag+CenterProperty")]
            pub CenterProperty = crate::Unity::Properties::Internal::BoundsPropertyBag_CenterProperty;
            #[cfg(feature = "Unity+Properties+Internal+BoundsPropertyBag+ExtentsProperty")]
            pub ExtentsProperty = crate::Unity::Properties::Internal::BoundsPropertyBag_ExtentsProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsPropertyBag+CenterProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsPropertyBag/CenterProperty", feature = "Unity+Properties+Internal+BoundsPropertyBag+CenterProperty")]
    class BoundsPropertyBag_CenterProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Bounds, crate::UnityEngine::Vector3> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Bounds>) -> crate::UnityEngine::Vector3;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Bounds>, value: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsPropertyBag+ExtentsProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsPropertyBag/ExtentsProperty", feature = "Unity+Properties+Internal+BoundsPropertyBag+ExtentsProperty")]
    class BoundsPropertyBag_ExtentsProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Bounds, crate::UnityEngine::Vector3> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Bounds>) -> crate::UnityEngine::Vector3;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Bounds>, value: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
