use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectIntPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectIntPropertyBag", feature = "Unity+Properties+Internal+RectIntPropertyBag")]
    class RectIntPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::RectInt> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+RectIntPropertyBag+HeightProperty")]
            pub HeightProperty = crate::Unity::Properties::Internal::RectIntPropertyBag_HeightProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectIntPropertyBag+WidthProperty")]
            pub WidthProperty = crate::Unity::Properties::Internal::RectIntPropertyBag_WidthProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectIntPropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::RectIntPropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectIntPropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::RectIntPropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectIntPropertyBag+HeightProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectIntPropertyBag/HeightProperty", feature = "Unity+Properties+Internal+RectIntPropertyBag+HeightProperty")]
    class RectIntPropertyBag_HeightProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::RectInt, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectIntPropertyBag+WidthProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectIntPropertyBag/WidthProperty", feature = "Unity+Properties+Internal+RectIntPropertyBag+WidthProperty")]
    class RectIntPropertyBag_WidthProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::RectInt, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectIntPropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectIntPropertyBag/XProperty", feature = "Unity+Properties+Internal+RectIntPropertyBag+XProperty")]
    class RectIntPropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::RectInt, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectIntPropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectIntPropertyBag/YProperty", feature = "Unity+Properties+Internal+RectIntPropertyBag+YProperty")]
    class RectIntPropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::RectInt, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::RectInt>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
