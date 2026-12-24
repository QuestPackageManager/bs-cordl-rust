use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IExposedPropertyTable")]
cordl_type! {
    #[il2cpp("UnityEngine", "IExposedPropertyTable", feature = "UnityEngine+IExposedPropertyTable")]
    interface IExposedPropertyTable, contract = IExposedPropertyTable_Methods {
        methods {
            virtual(0) fn GetReferenceValue(id: crate::UnityEngine::PropertyName, idValid: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::Object>;
        }
    }
}
