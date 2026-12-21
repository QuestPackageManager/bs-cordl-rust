use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2PropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2PropertyBag", feature = "Unity+Properties+Internal+Vector2PropertyBag")]
    class Vector2PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Vector2> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+Vector2PropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::Vector2PropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector2PropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::Vector2PropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2PropertyBag/XProperty", feature = "Unity+Properties+Internal+Vector2PropertyBag+XProperty")]
    class Vector2PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector2, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector2PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector2PropertyBag/YProperty", feature = "Unity+Properties+Internal+Vector2PropertyBag+YProperty")]
    class Vector2PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector2, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector2>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
