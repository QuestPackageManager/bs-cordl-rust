use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3IntPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3IntPropertyBag", feature = "Unity+Properties+Internal+Vector3IntPropertyBag")]
    class Vector3IntPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Vector3Int> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+Vector3IntPropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::Vector3IntPropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector3IntPropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::Vector3IntPropertyBag_YProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector3IntPropertyBag+ZProperty")]
            pub ZProperty = crate::Unity::Properties::Internal::Vector3IntPropertyBag_ZProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3IntPropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3IntPropertyBag/XProperty", feature = "Unity+Properties+Internal+Vector3IntPropertyBag+XProperty")]
    class Vector3IntPropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3Int, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3IntPropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3IntPropertyBag/YProperty", feature = "Unity+Properties+Internal+Vector3IntPropertyBag+YProperty")]
    class Vector3IntPropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3Int, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3IntPropertyBag+ZProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3IntPropertyBag/ZProperty", feature = "Unity+Properties+Internal+Vector3IntPropertyBag+ZProperty")]
    class Vector3IntPropertyBag_ZProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3Int, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3Int>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
