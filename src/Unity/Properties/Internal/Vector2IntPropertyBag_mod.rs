use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2IntPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2IntPropertyBag", feature = "Unity+Properties+Internal+Vector2IntPropertyBag")]
    class Vector2IntPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Vector2Int> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+Vector2IntPropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::Vector2IntPropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector2IntPropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::Vector2IntPropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2IntPropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2IntPropertyBag/XProperty", feature = "Unity+Properties+Internal+Vector2IntPropertyBag+XProperty")]
    class Vector2IntPropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector2Int, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2Int>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2Int>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2IntPropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2IntPropertyBag/YProperty", feature = "Unity+Properties+Internal+Vector2IntPropertyBag+YProperty")]
    class Vector2IntPropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector2Int, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2Int>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2Int>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
