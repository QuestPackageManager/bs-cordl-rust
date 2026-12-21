use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsIntPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsIntPropertyBag", feature = "Unity+Properties+Internal+BoundsIntPropertyBag")]
    class BoundsIntPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::BoundsInt> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+BoundsIntPropertyBag+PositionProperty")]
            pub PositionProperty = crate::Unity::Properties::Internal::BoundsIntPropertyBag_PositionProperty;
            #[cfg(feature = "Unity+Properties+Internal+BoundsIntPropertyBag+SizeProperty")]
            pub SizeProperty = crate::Unity::Properties::Internal::BoundsIntPropertyBag_SizeProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsIntPropertyBag+PositionProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsIntPropertyBag/PositionProperty", feature = "Unity+Properties+Internal+BoundsIntPropertyBag+PositionProperty")]
    class BoundsIntPropertyBag_PositionProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::BoundsInt, crate::UnityEngine::Vector3Int> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::BoundsInt>) -> crate::UnityEngine::Vector3Int;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::BoundsInt>, value: crate::UnityEngine::Vector3Int);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+BoundsIntPropertyBag+SizeProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "BoundsIntPropertyBag/SizeProperty", feature = "Unity+Properties+Internal+BoundsIntPropertyBag+SizeProperty")]
    class BoundsIntPropertyBag_SizeProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::BoundsInt, crate::UnityEngine::Vector3Int> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::BoundsInt>) -> crate::UnityEngine::Vector3Int;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::BoundsInt>, value: crate::UnityEngine::Vector3Int);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
