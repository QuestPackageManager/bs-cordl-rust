use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemJobs+NativeParticleData")]
cordl_type! {
    #[il2cpp("UnityEngine.ParticleSystemJobs", "NativeParticleData", feature = "UnityEngine+ParticleSystemJobs+NativeParticleData")]
    struct NativeParticleData {
        fields {
            pub count: i32,
            pub positions: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub velocities: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub axisOfRotations: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub rotations: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub rotationalSpeeds: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub sizes: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3,
            pub startColors: __il::Gc<__il::Il2CppObject>,
            pub aliveTimePercent: __il::Gc<__il::Il2CppObject>,
            pub inverseStartLifetimes: __il::Gc<__il::Il2CppObject>,
            pub randomSeeds: __il::Gc<__il::Il2CppObject>,
            pub customData1: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array4,
            pub customData2: crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array4,
            pub meshIndices: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+ParticleSystemJobs+NativeParticleData+Array3")]
            pub Array3 = crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array3;
            #[cfg(feature = "UnityEngine+ParticleSystemJobs+NativeParticleData+Array4")]
            pub Array4 = crate::UnityEngine::ParticleSystemJobs::NativeParticleData_Array4;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemJobs+NativeParticleData+Array3")]
cordl_type! {
    #[il2cpp("UnityEngine.ParticleSystemJobs", "NativeParticleData/Array3", feature = "UnityEngine+ParticleSystemJobs+NativeParticleData+Array3")]
    struct NativeParticleData_Array3 {
        fields {
            pub x: __il::Gc<__il::Il2CppObject>,
            pub y: __il::Gc<__il::Il2CppObject>,
            pub z: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemJobs+NativeParticleData+Array4")]
cordl_type! {
    #[il2cpp("UnityEngine.ParticleSystemJobs", "NativeParticleData/Array4", feature = "UnityEngine+ParticleSystemJobs+NativeParticleData+Array4")]
    struct NativeParticleData_Array4 {
        fields {
            pub x: __il::Gc<__il::Il2CppObject>,
            pub y: __il::Gc<__il::Il2CppObject>,
            pub z: __il::Gc<__il::Il2CppObject>,
            pub w: __il::Gc<__il::Il2CppObject>,
        }
    }
}
