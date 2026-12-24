use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BlocksBlade")]
cordl_type! {
    #[il2cpp("", "BlocksBlade", feature = "BlocksBlade")]
    class BlocksBlade: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _elementMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _numberOfElements: i32,
            pub _radius: f32,
            pub _length: f32,
            pub _minVelocity: f32,
            pub _maxVelocity: f32,
            pub _elementWidth: f32,
            pub _minElementLength: f32,
            pub _maxElementLength: f32,
            pub _color_k__BackingField: crate::UnityEngine::Color,
            pub _elements: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BlocksBlade_Element>>>,
            pub _positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _sizes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _matrices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub _materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub _layer: i32,
        }
        types {
            #[cfg(feature = "BlocksBlade+Element")]
            pub Element = crate::GlobalNamespace::BlocksBlade_Element;
        }
        methods {
            ctor fn New();
            inst fn RandomPointOnCircle(radius: f32) -> crate::UnityEngine::Vector2;
            inst fn SetUpElement(element: __il::Gc<crate::GlobalNamespace::BlocksBlade_Element>, velocity: f32, color: crate::UnityEngine::Color);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
#[cfg(feature = "cordl_class_BlocksBlade+Element")]
cordl_type! {
    #[il2cpp("", "BlocksBlade/Element", feature = "BlocksBlade+Element")]
    class BlocksBlade_Element: __il::Il2CppObject {
        fields {
            pub idx: i32,
            pub velocity: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
