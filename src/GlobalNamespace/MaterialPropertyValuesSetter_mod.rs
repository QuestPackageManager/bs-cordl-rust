use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter", feature = "MaterialPropertyValuesSetter")]
    class MaterialPropertyValuesSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _floats: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameFloatValuePair>>>,
            pub _vectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameVectorValuePair>>>,
            pub _colors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameColorValuePair>>>,
            pub _ints: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameIntValuePair>>>,
        }
        types {
            #[cfg(feature = "MaterialPropertyValuesSetter+PropertyNameColorValuePair")]
            pub PropertyNameColorValuePair = crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameColorValuePair;
            #[cfg(feature = "MaterialPropertyValuesSetter+PropertyNameFloatValuePair")]
            pub PropertyNameFloatValuePair = crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameFloatValuePair;
            #[cfg(feature = "MaterialPropertyValuesSetter+PropertyNameIntValuePair")]
            pub PropertyNameIntValuePair = crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameIntValuePair;
            #[cfg(feature = "MaterialPropertyValuesSetter+PropertyNameVectorValuePair")]
            pub PropertyNameVectorValuePair = crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyNameVectorValuePair;
            #[cfg(feature = "MaterialPropertyValuesSetter+PropertyValuePairBase")]
            pub PropertyValuePairBase = crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyValuePairBase;
        }
        methods {
            inst fn ApplyParams();
            ctor fn New();
            inst fn OnValidate();
            inst fn RefreshPropertyIds();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter+PropertyNameColorValuePair")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter/PropertyNameColorValuePair", feature = "MaterialPropertyValuesSetter+PropertyNameColorValuePair")]
    class MaterialPropertyValuesSetter_PropertyNameColorValuePair: crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyValuePairBase, fields_at = 0x1c {
        fields {
            pub color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter+PropertyNameFloatValuePair")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter/PropertyNameFloatValuePair", feature = "MaterialPropertyValuesSetter+PropertyNameFloatValuePair")]
    class MaterialPropertyValuesSetter_PropertyNameFloatValuePair: crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyValuePairBase, fields_at = 0x1c {
        fields {
            pub value: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter+PropertyNameIntValuePair")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter/PropertyNameIntValuePair", feature = "MaterialPropertyValuesSetter+PropertyNameIntValuePair")]
    class MaterialPropertyValuesSetter_PropertyNameIntValuePair: crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyValuePairBase, fields_at = 0x1c {
        fields {
            pub value: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter+PropertyNameVectorValuePair")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter/PropertyNameVectorValuePair", feature = "MaterialPropertyValuesSetter+PropertyNameVectorValuePair")]
    class MaterialPropertyValuesSetter_PropertyNameVectorValuePair: crate::GlobalNamespace::MaterialPropertyValuesSetter_PropertyValuePairBase, fields_at = 0x1c {
        fields {
            pub vector: crate::UnityEngine::Vector4,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyValuesSetter+PropertyValuePairBase")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyValuesSetter/PropertyValuePairBase", feature = "MaterialPropertyValuesSetter+PropertyValuePairBase")]
    class MaterialPropertyValuesSetter_PropertyValuePairBase: __il::Il2CppObject {
        fields {
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _propertyId_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn RefreshPropertyId();
            inst fn _ctor() = ".ctor";
            inst fn get_propertyId() -> i32;
            inst fn set_propertyId(value: i32);
        }
    }
}
