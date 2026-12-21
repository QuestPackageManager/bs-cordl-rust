use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HumanBone")]
cordl_type! {
    #[il2cpp("UnityEngine", "HumanBone", feature = "UnityEngine+HumanBone")]
    struct HumanBone {
        fields {
            pub m_BoneName: __il::Gc<__il::Il2CppString>,
            pub m_HumanName: __il::Gc<__il::Il2CppString>,
            pub limit: crate::UnityEngine::HumanLimit,
        }
    }
}
