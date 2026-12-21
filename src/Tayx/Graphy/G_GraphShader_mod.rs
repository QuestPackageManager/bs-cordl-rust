use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+G_GraphShader")]
cordl_type! {
    #[il2cpp("Tayx.Graphy", "G_GraphShader", feature = "Tayx+Graphy+G_GraphShader")]
    class G_GraphShader: __il::Il2CppObject {
        fields {
            pub ArrayMaxSize: i32,
            pub ShaderArrayValues: __il::Gc<__il::Il2CppArray<f32>>,
            pub Image: __il::Gc<crate::UnityEngine::UI::Image>,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Name_Length: __il::Gc<__il::Il2CppString>,
            pub Average: f32,
            pub m_averagePropertyId: i32,
            pub GoodThreshold: f32,
            pub CautionThreshold: f32,
            pub m_goodThresholdPropertyId: i32,
            pub m_cautionThresholdPropertyId: i32,
            pub GoodColor: crate::UnityEngine::Color,
            pub CautionColor: crate::UnityEngine::Color,
            pub CriticalColor: crate::UnityEngine::Color,
            pub m_goodColorPropertyId: i32,
            pub m_cautionColorPropertyId: i32,
            pub m_criticalColorPropertyId: i32,
        }
        consts {
            ArrayMaxSizeFull: i32 = 512i32;
            ArrayMaxSizeLight: i32 = 128i32;
        }
        methods {
            inst fn InitializeShader();
            ctor fn New();
            inst fn UpdateArray();
            inst fn UpdateAverage();
            inst fn UpdateColors();
            inst fn UpdatePoints();
            inst fn UpdateThresholds();
            inst fn _ctor() = ".ctor";
        }
    }
}
