use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem", feature = "UnityEngine+ParticleSystem")]
    class ParticleSystem: crate::UnityEngine::Component, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+ParticleSystem+CollisionModule")]
            pub CollisionModule = crate::UnityEngine::ParticleSystem_CollisionModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+ColorBySpeedModule")]
            pub ColorBySpeedModule = crate::UnityEngine::ParticleSystem_ColorBySpeedModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+ColorOverLifetimeModule")]
            pub ColorOverLifetimeModule = crate::UnityEngine::ParticleSystem_ColorOverLifetimeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+CustomDataModule")]
            pub CustomDataModule = crate::UnityEngine::ParticleSystem_CustomDataModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+EmissionModule")]
            pub EmissionModule = crate::UnityEngine::ParticleSystem_EmissionModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+EmitParams")]
            pub EmitParams = crate::UnityEngine::ParticleSystem_EmitParams;
            #[cfg(feature = "UnityEngine+ParticleSystem+ExternalForcesModule")]
            pub ExternalForcesModule = crate::UnityEngine::ParticleSystem_ExternalForcesModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+ForceOverLifetimeModule")]
            pub ForceOverLifetimeModule = crate::UnityEngine::ParticleSystem_ForceOverLifetimeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+InheritVelocityModule")]
            pub InheritVelocityModule = crate::UnityEngine::ParticleSystem_InheritVelocityModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+LifetimeByEmitterSpeedModule")]
            pub LifetimeByEmitterSpeedModule = crate::UnityEngine::ParticleSystem_LifetimeByEmitterSpeedModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+LightsModule")]
            pub LightsModule = crate::UnityEngine::ParticleSystem_LightsModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+LimitVelocityOverLifetimeModule")]
            pub LimitVelocityOverLifetimeModule = crate::UnityEngine::ParticleSystem_LimitVelocityOverLifetimeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+MainModule")]
            pub MainModule = crate::UnityEngine::ParticleSystem_MainModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+MinMaxCurve")]
            pub MinMaxCurve = crate::UnityEngine::ParticleSystem_MinMaxCurve;
            #[cfg(feature = "UnityEngine+ParticleSystem+MinMaxCurveBlittable")]
            pub MinMaxCurveBlittable = crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable;
            #[cfg(feature = "UnityEngine+ParticleSystem+MinMaxGradient")]
            pub MinMaxGradient = crate::UnityEngine::ParticleSystem_MinMaxGradient;
            #[cfg(feature = "UnityEngine+ParticleSystem+MinMaxGradientBlittable")]
            pub MinMaxGradientBlittable = crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable;
            #[cfg(feature = "UnityEngine+ParticleSystem+NoiseModule")]
            pub NoiseModule = crate::UnityEngine::ParticleSystem_NoiseModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+Particle")]
            pub Particle = crate::UnityEngine::ParticleSystem_Particle;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState")]
            pub PlaybackState = crate::UnityEngine::ParticleSystem_PlaybackState;
            #[cfg(feature = "UnityEngine+ParticleSystem+RotationBySpeedModule")]
            pub RotationBySpeedModule = crate::UnityEngine::ParticleSystem_RotationBySpeedModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+RotationOverLifetimeModule")]
            pub RotationOverLifetimeModule = crate::UnityEngine::ParticleSystem_RotationOverLifetimeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+ShapeModule")]
            pub ShapeModule = crate::UnityEngine::ParticleSystem_ShapeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+SizeBySpeedModule")]
            pub SizeBySpeedModule = crate::UnityEngine::ParticleSystem_SizeBySpeedModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+SizeOverLifetimeModule")]
            pub SizeOverLifetimeModule = crate::UnityEngine::ParticleSystem_SizeOverLifetimeModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+SubEmittersModule")]
            pub SubEmittersModule = crate::UnityEngine::ParticleSystem_SubEmittersModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+TextureSheetAnimationModule")]
            pub TextureSheetAnimationModule = crate::UnityEngine::ParticleSystem_TextureSheetAnimationModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+TrailModule")]
            pub TrailModule = crate::UnityEngine::ParticleSystem_TrailModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+Trails")]
            pub Trails = crate::UnityEngine::ParticleSystem_Trails;
            #[cfg(feature = "UnityEngine+ParticleSystem+TriggerModule")]
            pub TriggerModule = crate::UnityEngine::ParticleSystem_TriggerModule;
            #[cfg(feature = "UnityEngine+ParticleSystem+VelocityOverLifetimeModule")]
            pub VelocityOverLifetimeModule = crate::UnityEngine::ParticleSystem_VelocityOverLifetimeModule;
        }
        methods {
            inst fn AllocateAxisOfRotationAttribute();
            static fn AllocateAxisOfRotationAttribute_Injected(_unity_self: crate::System::IntPtr);
            inst fn AllocateCustomDataAttribute(stream: crate::UnityEngine::ParticleSystemCustomData);
            static fn AllocateCustomDataAttribute_Injected(_unity_self: crate::System::IntPtr, stream: crate::UnityEngine::ParticleSystemCustomData);
            inst fn AllocateMeshIndexAttribute();
            static fn AllocateMeshIndexAttribute_Injected(_unity_self: crate::System::IntPtr);
            inst fn Clear_1() = "Clear";
            static fn Clear_Injected(_unity_self: crate::System::IntPtr, withChildren: bool);
            inst fn Clear__cordl_bool0(withChildren: bool) = "Clear";
            static fn CopyManagedJobData(systemPtr: __il::Gc<__il::Il2CppObject>, particleData: __il::ByRefMut<crate::UnityEngine::ParticleSystemJobs::NativeParticleData>);
            inst fn EmitOld_Internal(particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>);
            static fn EmitOld_Internal_Injected(_unity_self: crate::System::IntPtr, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>);
            static fn Emit_Injected(_unity_self: crate::System::IntPtr, emitParams: __il::ByRef<crate::UnityEngine::ParticleSystem_EmitParams>, count: i32);
            inst fn Emit_Internal(count: i32);
            static fn Emit_Internal_Injected(_unity_self: crate::System::IntPtr, count: i32);
            inst fn Emit_ParticleSystem_EmitParams_i32_3(emitParams: crate::UnityEngine::ParticleSystem_EmitParams, count: i32) = "Emit";
            inst fn Emit_ParticleSystem_Particle1(particle: crate::UnityEngine::ParticleSystem_Particle) = "Emit";
            inst fn Emit_Vector3_Vector3_f32_f32_Color32_0(position: crate::UnityEngine::Vector3, velocity: crate::UnityEngine::Vector3, _cordl_size: f32, lifetime: f32, color: crate::UnityEngine::Color32) = "Emit";
            inst fn Emit_i32_2(count: i32) = "Emit";
            inst fn GetCustomParticleData(customData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, streamIndex: crate::UnityEngine::ParticleSystemCustomData) -> i32;
            static fn GetCustomParticleData_Injected(_unity_self: crate::System::IntPtr, customData: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>, streamIndex: crate::UnityEngine::ParticleSystemCustomData) -> i32;
            inst fn GetManagedJobData() -> __il::Gc<__il::Il2CppObject>;
            static fn GetManagedJobData_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetManagedJobHandle() -> crate::Unity::Jobs::JobHandle;
            static fn GetManagedJobHandle_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn GetParticleCurrentColor(particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> crate::UnityEngine::Color32;
            static fn GetParticleCurrentColor_Injected(_unity_self: crate::System::IntPtr, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>, ret: __il::ByRefMut<crate::UnityEngine::Color32>);
            inst fn GetParticleCurrentSize(particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> f32;
            inst fn GetParticleCurrentSize3D(particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> crate::UnityEngine::Vector3;
            static fn GetParticleCurrentSize3D_Injected(_unity_self: crate::System::IntPtr, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetParticleCurrentSize_Injected(_unity_self: crate::System::IntPtr, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> f32;
            inst fn GetParticleMeshIndex(particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> i32;
            static fn GetParticleMeshIndex_Injected(_unity_self: crate::System::IntPtr, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) -> i32;
            inst fn GetParticlesWithNativeArray(particles: crate::System::IntPtr, particlesLength: i32, _cordl_size: i32, offset: i32) -> i32;
            static fn GetParticlesWithNativeArray_Injected(_unity_self: crate::System::IntPtr, particles: crate::System::IntPtr, particlesLength: i32, _cordl_size: i32, offset: i32) -> i32;
            inst fn GetParticles_Il2CppArray2(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>) -> i32 = "GetParticles";
            inst fn GetParticles_Il2CppArray_i32_1(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, _cordl_size: i32) -> i32 = "GetParticles";
            inst fn GetParticles_Il2CppArray_i32_i32_0(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, _cordl_size: i32, offset: i32) -> i32 = "GetParticles";
            static fn GetParticles_Injected(_unity_self: crate::System::IntPtr, particles: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, _cordl_size: i32, offset: i32) -> i32;
            inst fn GetParticles_NativeArray_1_5(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>) -> i32 = "GetParticles";
            inst fn GetParticles_NativeArray_1_i32_4(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, _cordl_size: i32) -> i32 = "GetParticles";
            inst fn GetParticles_NativeArray_1_i32_i32_3(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, _cordl_size: i32, offset: i32) -> i32 = "GetParticles";
            inst fn GetPlaybackState() -> crate::UnityEngine::ParticleSystem_PlaybackState;
            static fn GetPlaybackState_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::ParticleSystem_PlaybackState>);
            inst fn GetTrailDataInternal(trailData: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Trails>);
            static fn GetTrailDataInternal_Injected(_unity_self: crate::System::IntPtr, trailData: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Trails>);
            inst fn GetTrails_0() -> crate::UnityEngine::ParticleSystem_Trails = "GetTrails";
            inst fn GetTrails_ByRefMut1(trailData: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Trails>) -> i32 = "GetTrails";
            inst fn IsAlive_1() -> bool = "IsAlive";
            static fn IsAlive_Injected(_unity_self: crate::System::IntPtr, withChildren: bool) -> bool;
            inst fn IsAlive__cordl_bool0(withChildren: bool) -> bool = "IsAlive";
            ctor fn New();
            inst fn Pause_1() = "Pause";
            static fn Pause_Injected(_unity_self: crate::System::IntPtr, withChildren: bool);
            inst fn Pause__cordl_bool0(withChildren: bool) = "Pause";
            inst fn Play_1() = "Play";
            static fn Play_Injected(_unity_self: crate::System::IntPtr, withChildren: bool);
            inst fn Play__cordl_bool0(withChildren: bool) = "Play";
            static fn ResetPreMappedBufferMemory();
            static fn ScheduleManagedJob(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, additionalData: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleManagedJob_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, additionalData: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn SetCustomParticleData(customData: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, streamIndex: crate::UnityEngine::ParticleSystemCustomData);
            static fn SetCustomParticleData_Injected(_unity_self: crate::System::IntPtr, customData: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>, streamIndex: crate::UnityEngine::ParticleSystemCustomData);
            inst fn SetManagedJobHandle(handle: crate::Unity::Jobs::JobHandle);
            static fn SetManagedJobHandle_Injected(_unity_self: crate::System::IntPtr, handle: __il::ByRef<crate::Unity::Jobs::JobHandle>);
            static fn SetMaximumPreMappedBufferCounts(vertexBuffersCount: i32, indexBuffersCount: i32);
            inst fn SetParticlesAndTrailsWithNativeArray(particles: crate::System::IntPtr, trailData: crate::UnityEngine::ParticleSystem_Trails, particlesLength: i32, _cordl_size: i32, offset: i32);
            static fn SetParticlesAndTrailsWithNativeArray_Injected(_unity_self: crate::System::IntPtr, particles: crate::System::IntPtr, trailData: __il::ByRef<crate::UnityEngine::ParticleSystem_Trails>, particlesLength: i32, _cordl_size: i32, offset: i32);
            inst fn SetParticlesAndTrails_Il2CppArray2(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, trailData: crate::UnityEngine::ParticleSystem_Trails) = "SetParticlesAndTrails";
            inst fn SetParticlesAndTrails_Il2CppArray_i32_1(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, trailData: crate::UnityEngine::ParticleSystem_Trails, _cordl_size: i32) = "SetParticlesAndTrails";
            inst fn SetParticlesAndTrails_Il2CppArray_i32_i32_0(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, trailData: crate::UnityEngine::ParticleSystem_Trails, _cordl_size: i32, offset: i32) = "SetParticlesAndTrails";
            static fn SetParticlesAndTrails_Injected(_unity_self: crate::System::IntPtr, particles: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, trailData: __il::ByRef<crate::UnityEngine::ParticleSystem_Trails>, _cordl_size: i32, offset: i32);
            inst fn SetParticlesAndTrails_NativeArray_1_5(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, trailData: crate::UnityEngine::ParticleSystem_Trails) = "SetParticlesAndTrails";
            inst fn SetParticlesAndTrails_NativeArray_1_i32_4(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, trailData: crate::UnityEngine::ParticleSystem_Trails, _cordl_size: i32) = "SetParticlesAndTrails";
            inst fn SetParticlesAndTrails_NativeArray_1_i32_i32_3(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, trailData: crate::UnityEngine::ParticleSystem_Trails, _cordl_size: i32, offset: i32) = "SetParticlesAndTrails";
            inst fn SetParticlesWithNativeArray(particles: crate::System::IntPtr, particlesLength: i32, _cordl_size: i32, offset: i32);
            static fn SetParticlesWithNativeArray_Injected(_unity_self: crate::System::IntPtr, particles: crate::System::IntPtr, particlesLength: i32, _cordl_size: i32, offset: i32);
            inst fn SetParticles_Il2CppArray2(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>) = "SetParticles";
            inst fn SetParticles_Il2CppArray_i32_1(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, _cordl_size: i32) = "SetParticles";
            inst fn SetParticles_Il2CppArray_i32_i32_0(particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>, _cordl_size: i32, offset: i32) = "SetParticles";
            static fn SetParticles_Injected(_unity_self: crate::System::IntPtr, particles: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, _cordl_size: i32, offset: i32);
            inst fn SetParticles_NativeArray_1_5(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>) = "SetParticles";
            inst fn SetParticles_NativeArray_1_i32_4(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, _cordl_size: i32) = "SetParticles";
            inst fn SetParticles_NativeArray_1_i32_i32_3(particles: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ParticleSystem_Particle>, _cordl_size: i32, offset: i32) = "SetParticles";
            inst fn SetPlaybackState(playbackState: crate::UnityEngine::ParticleSystem_PlaybackState);
            static fn SetPlaybackState_Injected(_unity_self: crate::System::IntPtr, playbackState: __il::ByRef<crate::UnityEngine::ParticleSystem_PlaybackState>);
            inst fn SetTrails(trailData: crate::UnityEngine::ParticleSystem_Trails);
            static fn SetTrails_Injected(_unity_self: crate::System::IntPtr, trailData: __il::ByRef<crate::UnityEngine::ParticleSystem_Trails>);
            static fn Simulate_Injected(_unity_self: crate::System::IntPtr, t: f32, withChildren: bool, restart: bool, fixedTimeStep: bool);
            inst fn Simulate__cordl_bool2(t: f32, withChildren: bool) = "Simulate";
            inst fn Simulate__cordl_bool__cordl_bool1(t: f32, withChildren: bool, restart: bool) = "Simulate";
            inst fn Simulate__cordl_bool__cordl_bool__cordl_bool0(t: f32, withChildren: bool, restart: bool, fixedTimeStep: bool) = "Simulate";
            inst fn Simulate_f32_3(t: f32) = "Simulate";
            inst fn Stop_2() = "Stop";
            static fn Stop_Injected(_unity_self: crate::System::IntPtr, withChildren: bool, stopBehavior: crate::UnityEngine::ParticleSystemStopBehavior);
            inst fn Stop__cordl_bool1(withChildren: bool) = "Stop";
            inst fn Stop__cordl_bool_ParticleSystemStopBehavior0(withChildren: bool, stopBehavior: crate::UnityEngine::ParticleSystemStopBehavior) = "Stop";
            inst fn TriggerSubEmitterForAllParticles(subEmitterIndex: i32);
            static fn TriggerSubEmitterForAllParticles_Injected(_unity_self: crate::System::IntPtr, subEmitterIndex: i32);
            inst fn TriggerSubEmitterForParticle(subEmitterIndex: i32, particle: crate::UnityEngine::ParticleSystem_Particle);
            static fn TriggerSubEmitterForParticle_Injected(_unity_self: crate::System::IntPtr, subEmitterIndex: i32, particle: __il::ByRef<crate::UnityEngine::ParticleSystem_Particle>);
            inst fn TriggerSubEmitterForParticles(subEmitterIndex: i32, particles: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystem_Particle>>);
            static fn TriggerSubEmitterForParticles_Injected(_unity_self: crate::System::IntPtr, subEmitterIndex: i32, particles: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            inst fn TriggerSubEmitter_ByRefMut1(subEmitterIndex: i32, particle: __il::ByRefMut<crate::UnityEngine::ParticleSystem_Particle>) = "TriggerSubEmitter";
            inst fn TriggerSubEmitter_List_1_2(subEmitterIndex: i32, particles: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystem_Particle>>) = "TriggerSubEmitter";
            inst fn TriggerSubEmitter_i32_0(subEmitterIndex: i32) = "TriggerSubEmitter";
            static fn UserJobCanBeScheduled() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_automaticCullingEnabled() -> bool;
            inst fn get_collision() -> crate::UnityEngine::ParticleSystem_CollisionModule;
            inst fn get_colorBySpeed() -> crate::UnityEngine::ParticleSystem_ColorBySpeedModule;
            inst fn get_colorOverLifetime() -> crate::UnityEngine::ParticleSystem_ColorOverLifetimeModule;
            inst fn get_customData() -> crate::UnityEngine::ParticleSystem_CustomDataModule;
            inst fn get_duration() -> f32;
            inst fn get_emission() -> crate::UnityEngine::ParticleSystem_EmissionModule;
            inst fn get_emissionRate() -> f32;
            inst fn get_enableEmission() -> bool;
            inst fn get_externalForces() -> crate::UnityEngine::ParticleSystem_ExternalForcesModule;
            inst fn get_forceOverLifetime() -> crate::UnityEngine::ParticleSystem_ForceOverLifetimeModule;
            inst fn get_gravityModifier() -> f32;
            inst fn get_has3DParticleRotations() -> bool;
            static fn get_has3DParticleRotations_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasNonUniformParticleSizes() -> bool;
            static fn get_hasNonUniformParticleSizes_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_inheritVelocity() -> crate::UnityEngine::ParticleSystem_InheritVelocityModule;
            inst fn get_isEmitting() -> bool;
            static fn get_isEmitting_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPaused() -> bool;
            static fn get_isPaused_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPlaying() -> bool;
            static fn get_isPlaying_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isStopped() -> bool;
            static fn get_isStopped_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_lifetimeByEmitterSpeed() -> crate::UnityEngine::ParticleSystem_LifetimeByEmitterSpeedModule;
            inst fn get_lights() -> crate::UnityEngine::ParticleSystem_LightsModule;
            inst fn get_limitVelocityOverLifetime() -> crate::UnityEngine::ParticleSystem_LimitVelocityOverLifetimeModule;
            inst fn get_loop() -> bool;
            inst fn get_main() -> crate::UnityEngine::ParticleSystem_MainModule;
            inst fn get_maxParticles() -> i32;
            inst fn get_noise() -> crate::UnityEngine::ParticleSystem_NoiseModule;
            inst fn get_particleCount() -> i32;
            static fn get_particleCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_playOnAwake() -> bool;
            inst fn get_playbackSpeed() -> f32;
            inst fn get_proceduralSimulationSupported() -> bool;
            static fn get_proceduralSimulationSupported_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_randomSeed() -> u32;
            static fn get_randomSeed_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_rotationBySpeed() -> crate::UnityEngine::ParticleSystem_RotationBySpeedModule;
            inst fn get_rotationOverLifetime() -> crate::UnityEngine::ParticleSystem_RotationOverLifetimeModule;
            inst fn get_scalingMode() -> crate::UnityEngine::ParticleSystemScalingMode;
            inst fn get_shape() -> crate::UnityEngine::ParticleSystem_ShapeModule;
            inst fn get_simulationSpace() -> crate::UnityEngine::ParticleSystemSimulationSpace;
            inst fn get_sizeBySpeed() -> crate::UnityEngine::ParticleSystem_SizeBySpeedModule;
            inst fn get_sizeOverLifetime() -> crate::UnityEngine::ParticleSystem_SizeOverLifetimeModule;
            inst fn get_startColor() -> crate::UnityEngine::Color;
            inst fn get_startDelay() -> f32;
            inst fn get_startLifetime() -> f32;
            inst fn get_startRotation() -> f32;
            inst fn get_startRotation3D() -> crate::UnityEngine::Vector3;
            inst fn get_startSize() -> f32;
            inst fn get_startSpeed() -> f32;
            inst fn get_subEmitters() -> crate::UnityEngine::ParticleSystem_SubEmittersModule;
            inst fn get_textureSheetAnimation() -> crate::UnityEngine::ParticleSystem_TextureSheetAnimationModule;
            inst fn get_time() -> f32;
            static fn get_time_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_totalTime() -> f32;
            static fn get_totalTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_trails() -> crate::UnityEngine::ParticleSystem_TrailModule;
            inst fn get_trigger() -> crate::UnityEngine::ParticleSystem_TriggerModule;
            inst fn get_useAutoRandomSeed() -> bool;
            static fn get_useAutoRandomSeed_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_velocityOverLifetime() -> crate::UnityEngine::ParticleSystem_VelocityOverLifetimeModule;
            inst fn set_emissionRate(value: f32);
            inst fn set_enableEmission(value: bool);
            inst fn set_gravityModifier(value: f32);
            inst fn set_loop(value: bool);
            inst fn set_maxParticles(value: i32);
            inst fn set_playOnAwake(value: bool);
            inst fn set_playbackSpeed(value: f32);
            inst fn set_randomSeed(value: u32);
            static fn set_randomSeed_Injected(_unity_self: crate::System::IntPtr, value: u32);
            inst fn set_scalingMode(value: crate::UnityEngine::ParticleSystemScalingMode);
            inst fn set_simulationSpace(value: crate::UnityEngine::ParticleSystemSimulationSpace);
            inst fn set_startColor(value: crate::UnityEngine::Color);
            inst fn set_startDelay(value: f32);
            inst fn set_startLifetime(value: f32);
            inst fn set_startRotation(value: f32);
            inst fn set_startRotation3D(value: crate::UnityEngine::Vector3);
            inst fn set_startSize(value: f32);
            inst fn set_startSpeed(value: f32);
            inst fn set_time(value: f32);
            static fn set_time_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_useAutoRandomSeed(value: bool);
            static fn set_useAutoRandomSeed_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+CollisionModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/CollisionModule", feature = "UnityEngine+ParticleSystem+CollisionModule")]
    struct ParticleSystem_CollisionModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+ColorBySpeedModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/ColorBySpeedModule", feature = "UnityEngine+ParticleSystem+ColorBySpeedModule")]
    struct ParticleSystem_ColorBySpeedModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+ColorOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/ColorOverLifetimeModule", feature = "UnityEngine+ParticleSystem+ColorOverLifetimeModule")]
    struct ParticleSystem_ColorOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+CustomDataModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/CustomDataModule", feature = "UnityEngine+ParticleSystem+CustomDataModule")]
    struct ParticleSystem_CustomDataModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+EmissionModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/EmissionModule", feature = "UnityEngine+ParticleSystem+EmissionModule")]
    struct ParticleSystem_EmissionModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
            inst fn get_enabled() -> bool;
            inst fn get_rateOverTimeMultiplier() -> f32;
            inst fn set_enabled(value: bool);
            inst fn set_rateOverTime(value: crate::UnityEngine::ParticleSystem_MinMaxCurve);
            inst fn set_rateOverTimeBlittable(value: crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable);
            static fn set_rateOverTimeBlittable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_EmissionModule>, value: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+EmitParams")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/EmitParams", feature = "UnityEngine+ParticleSystem+EmitParams")]
    struct ParticleSystem_EmitParams {
        fields {
            pub m_Particle: crate::UnityEngine::ParticleSystem_Particle,
            pub m_PositionSet: bool,
            pub m_VelocitySet: bool,
            pub m_AxisOfRotationSet: bool,
            pub m_RotationSet: bool,
            pub m_AngularVelocitySet: bool,
            pub m_StartSizeSet: bool,
            pub m_StartColorSet: bool,
            pub m_RandomSeedSet: bool,
            pub m_StartLifetimeSet: bool,
            pub m_MeshIndexSet: bool,
            pub m_ApplyShapeToPosition: bool,
        }
        methods {
            inst fn set_applyShapeToPosition(value: bool);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation3D(value: crate::UnityEngine::Vector3);
            inst fn set_startColor(value: crate::UnityEngine::Color32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+ExternalForcesModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/ExternalForcesModule", feature = "UnityEngine+ParticleSystem+ExternalForcesModule")]
    struct ParticleSystem_ExternalForcesModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+ForceOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/ForceOverLifetimeModule", feature = "UnityEngine+ParticleSystem+ForceOverLifetimeModule")]
    struct ParticleSystem_ForceOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+InheritVelocityModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/InheritVelocityModule", feature = "UnityEngine+ParticleSystem+InheritVelocityModule")]
    struct ParticleSystem_InheritVelocityModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+LifetimeByEmitterSpeedModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/LifetimeByEmitterSpeedModule", feature = "UnityEngine+ParticleSystem+LifetimeByEmitterSpeedModule")]
    struct ParticleSystem_LifetimeByEmitterSpeedModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+LightsModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/LightsModule", feature = "UnityEngine+ParticleSystem+LightsModule")]
    struct ParticleSystem_LightsModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+LimitVelocityOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/LimitVelocityOverLifetimeModule", feature = "UnityEngine+ParticleSystem+LimitVelocityOverLifetimeModule")]
    struct ParticleSystem_LimitVelocityOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+MainModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/MainModule", feature = "UnityEngine+ParticleSystem+MainModule")]
    struct ParticleSystem_MainModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
            inst fn get_duration() -> f32;
            inst fn get_gravityModifierMultiplier() -> f32;
            inst fn get_loop() -> bool;
            inst fn get_maxParticles() -> i32;
            inst fn get_playOnAwake() -> bool;
            inst fn get_scalingMode() -> crate::UnityEngine::ParticleSystemScalingMode;
            inst fn get_simulationSpace() -> crate::UnityEngine::ParticleSystemSimulationSpace;
            inst fn get_simulationSpeed() -> f32;
            inst fn get_startColor() -> crate::UnityEngine::ParticleSystem_MinMaxGradient;
            inst fn get_startColorBlittable() -> crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable;
            static fn get_startColorBlittable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_MainModule>, ret: __il::ByRefMut<crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable>);
            inst fn get_startDelayMultiplier() -> f32;
            inst fn get_startLifetimeMultiplier() -> f32;
            inst fn get_startRotationMultiplier() -> f32;
            inst fn get_startRotationXMultiplier() -> f32;
            inst fn get_startRotationYMultiplier() -> f32;
            inst fn get_startRotationZMultiplier() -> f32;
            inst fn get_startSizeMultiplier() -> f32;
            inst fn get_startSpeedMultiplier() -> f32;
            inst fn set_gravityModifierMultiplier(value: f32);
            inst fn set_loop(value: bool);
            inst fn set_maxParticles(value: i32);
            inst fn set_playOnAwake(value: bool);
            inst fn set_scalingMode(value: crate::UnityEngine::ParticleSystemScalingMode);
            inst fn set_simulationSpace(value: crate::UnityEngine::ParticleSystemSimulationSpace);
            inst fn set_simulationSpeed(value: f32);
            inst fn set_startColor(value: crate::UnityEngine::ParticleSystem_MinMaxGradient);
            inst fn set_startColorBlittable(value: crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable);
            static fn set_startColorBlittable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_MainModule>, value: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable>);
            inst fn set_startDelayMultiplier(value: f32);
            inst fn set_startLifetime(value: crate::UnityEngine::ParticleSystem_MinMaxCurve);
            inst fn set_startLifetimeBlittable(value: crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable);
            static fn set_startLifetimeBlittable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_MainModule>, value: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable>);
            inst fn set_startLifetimeMultiplier(value: f32);
            inst fn set_startRotationMultiplier(value: f32);
            inst fn set_startRotationXMultiplier(value: f32);
            inst fn set_startRotationYMultiplier(value: f32);
            inst fn set_startRotationZMultiplier(value: f32);
            inst fn set_startSizeMultiplier(value: f32);
            inst fn set_startSpeed(value: crate::UnityEngine::ParticleSystem_MinMaxCurve);
            inst fn set_startSpeedBlittable(value: crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable);
            static fn set_startSpeedBlittable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_MainModule>, value: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable>);
            inst fn set_startSpeedMultiplier(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+MinMaxCurve")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/MinMaxCurve", feature = "UnityEngine+ParticleSystem+MinMaxCurve")]
    struct ParticleSystem_MinMaxCurve {
        fields {
            pub m_Mode: crate::UnityEngine::ParticleSystemCurveMode,
            pub m_CurveMultiplier: f32,
            pub m_CurveMin: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_CurveMax: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_ConstantMin: f32,
            pub m_ConstantMax: f32,
        }
        methods {
            inst fn _ctor_f32_0(constant: f32) = ".ctor";
            inst fn _ctor_f32_1(min: f32, max: f32) = ".ctor";
            static fn op_Implicit(constant: f32) -> crate::UnityEngine::ParticleSystem_MinMaxCurve;
            inst fn set_constantMax(value: f32);
            inst fn set_constantMin(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+MinMaxCurveBlittable")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/MinMaxCurveBlittable", feature = "UnityEngine+ParticleSystem+MinMaxCurveBlittable")]
    struct ParticleSystem_MinMaxCurveBlittable {
        fields {
            pub m_Mode: crate::UnityEngine::ParticleSystemCurveMode,
            pub m_CurveMultiplier: f32,
            pub m_CurveMin: crate::System::IntPtr,
            pub m_CurveMax: crate::System::IntPtr,
            pub m_ConstantMin: f32,
            pub m_ConstantMax: f32,
        }
        methods {
            static fn FromMixMaxCurve(minMaxCurve: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxCurve>) -> crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable;
            static fn op_Implicit(minMaxCurve: crate::UnityEngine::ParticleSystem_MinMaxCurve) -> crate::UnityEngine::ParticleSystem_MinMaxCurveBlittable;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+MinMaxGradient")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/MinMaxGradient", feature = "UnityEngine+ParticleSystem+MinMaxGradient")]
    struct ParticleSystem_MinMaxGradient {
        fields {
            pub m_Mode: crate::UnityEngine::ParticleSystemGradientMode,
            pub m_GradientMin: __il::Gc<crate::UnityEngine::Gradient>,
            pub m_GradientMax: __il::Gc<crate::UnityEngine::Gradient>,
            pub m_ColorMin: crate::UnityEngine::Color,
            pub m_ColorMax: crate::UnityEngine::Color,
        }
        methods {
            inst fn _ctor(color: crate::UnityEngine::Color) = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            static fn op_Implicit(color: crate::UnityEngine::Color) -> crate::UnityEngine::ParticleSystem_MinMaxGradient;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+MinMaxGradientBlittable")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/MinMaxGradientBlittable", feature = "UnityEngine+ParticleSystem+MinMaxGradientBlittable")]
    struct ParticleSystem_MinMaxGradientBlittable {
        fields {
            pub m_Mode: crate::UnityEngine::ParticleSystemGradientMode,
            pub m_GradientMin: crate::System::IntPtr,
            pub m_GradientMax: crate::System::IntPtr,
            pub m_ColorMin: crate::UnityEngine::Color,
            pub m_ColorMax: crate::UnityEngine::Color,
        }
        methods {
            static fn FromMixMaxGradient(minMaxGradient: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxGradient>) -> crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable;
            static fn ToMinMaxGradient(minMaxGradientBlittable: __il::ByRef<crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable>) -> crate::UnityEngine::ParticleSystem_MinMaxGradient;
            static fn op_Implicit_ParticleSystem_MinMaxGradient1(minMaxGradient: crate::UnityEngine::ParticleSystem_MinMaxGradient) -> crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable = "op_Implicit";
            static fn op_Implicit_ParticleSystem_MinMaxGradientBlittable0(minMaxGradientBlittable: crate::UnityEngine::ParticleSystem_MinMaxGradientBlittable) -> crate::UnityEngine::ParticleSystem_MinMaxGradient = "op_Implicit";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+NoiseModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/NoiseModule", feature = "UnityEngine+ParticleSystem+NoiseModule")]
    struct ParticleSystem_NoiseModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+Particle")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/Particle", feature = "UnityEngine+ParticleSystem+Particle")]
    struct ParticleSystem_Particle {
        fields {
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Velocity: crate::UnityEngine::Vector3,
            pub m_AnimatedVelocity: crate::UnityEngine::Vector3,
            pub m_InitialVelocity: crate::UnityEngine::Vector3,
            pub m_AxisOfRotation: crate::UnityEngine::Vector3,
            pub m_Rotation: crate::UnityEngine::Vector3,
            pub m_AngularVelocity: crate::UnityEngine::Vector3,
            pub m_StartSize: crate::UnityEngine::Vector3,
            pub m_StartColor: crate::UnityEngine::Color32,
            pub m_RandomSeed: u32,
            pub m_ParentRandomSeed: u32,
            pub m_Lifetime: f32,
            pub m_StartLifetime: f32,
            pub m_MeshIndex: i32,
            pub m_EmitAccumulator0: f32,
            pub m_EmitAccumulator1: f32,
            pub m_Flags: u32,
        }
        methods {
            inst fn set_angularVelocity3D(value: crate::UnityEngine::Vector3);
            inst fn set_lifetime(value: f32);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_randomSeed(value: u32);
            inst fn set_remainingLifetime(value: f32);
            inst fn set_rotation3D(value: crate::UnityEngine::Vector3);
            inst fn set_startColor(value: crate::UnityEngine::Color32);
            inst fn set_startLifetime(value: f32);
            inst fn set_startSize(value: f32);
            inst fn set_velocity(value: crate::UnityEngine::Vector3);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState", feature = "UnityEngine+ParticleSystem+PlaybackState")]
    struct ParticleSystem_PlaybackState {
        fields {
            pub m_AccumulatedDt: f32,
            pub m_StartDelay: f32,
            pub m_PlaybackTime: f32,
            pub m_RingBufferIndex: i32,
            pub m_Emission: crate::UnityEngine::ParticleSystem_PlaybackState_Emission,
            pub m_Initial: crate::UnityEngine::ParticleSystem_PlaybackState_Initial,
            pub m_Shape: crate::UnityEngine::ParticleSystem_PlaybackState_Shape,
            pub m_Force: crate::UnityEngine::ParticleSystem_PlaybackState_Force,
            pub m_Collision: crate::UnityEngine::ParticleSystem_PlaybackState_Collision,
            pub m_Noise: crate::UnityEngine::ParticleSystem_PlaybackState_Noise,
            pub m_Lights: crate::UnityEngine::ParticleSystem_PlaybackState_Lights,
            pub m_Trail: crate::UnityEngine::ParticleSystem_PlaybackState_Trail,
        }
        types {
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Collision")]
            pub Collision = crate::UnityEngine::ParticleSystem_PlaybackState_Collision;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Emission")]
            pub Emission = crate::UnityEngine::ParticleSystem_PlaybackState_Emission;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Force")]
            pub Force = crate::UnityEngine::ParticleSystem_PlaybackState_Force;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Initial")]
            pub Initial = crate::UnityEngine::ParticleSystem_PlaybackState_Initial;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Lights")]
            pub Lights = crate::UnityEngine::ParticleSystem_PlaybackState_Lights;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Noise")]
            pub Noise = crate::UnityEngine::ParticleSystem_PlaybackState_Noise;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Seed")]
            pub Seed = crate::UnityEngine::ParticleSystem_PlaybackState_Seed;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Seed4")]
            pub Seed4 = crate::UnityEngine::ParticleSystem_PlaybackState_Seed4;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Shape")]
            pub Shape = crate::UnityEngine::ParticleSystem_PlaybackState_Shape;
            #[cfg(feature = "UnityEngine+ParticleSystem+PlaybackState+Trail")]
            pub Trail = crate::UnityEngine::ParticleSystem_PlaybackState_Trail;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Collision")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Collision", feature = "UnityEngine+ParticleSystem+PlaybackState+Collision")]
    struct ParticleSystem_PlaybackState_Collision {
        fields {
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed4,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Emission")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Emission", feature = "UnityEngine+ParticleSystem+PlaybackState+Emission")]
    struct ParticleSystem_PlaybackState_Emission {
        fields {
            pub m_ParticleSpacing: f32,
            pub m_ToEmitAccumulator: f32,
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Force")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Force", feature = "UnityEngine+ParticleSystem+PlaybackState+Force")]
    struct ParticleSystem_PlaybackState_Force {
        fields {
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed4,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Initial")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Initial", feature = "UnityEngine+ParticleSystem+PlaybackState+Initial")]
    struct ParticleSystem_PlaybackState_Initial {
        fields {
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed4,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Lights")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Lights", feature = "UnityEngine+ParticleSystem+PlaybackState+Lights")]
    struct ParticleSystem_PlaybackState_Lights {
        fields {
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
            pub m_ParticleEmissionCounter: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Noise")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Noise", feature = "UnityEngine+ParticleSystem+PlaybackState+Noise")]
    struct ParticleSystem_PlaybackState_Noise {
        fields {
            pub m_ScrollOffset: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Seed")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Seed", feature = "UnityEngine+ParticleSystem+PlaybackState+Seed")]
    struct ParticleSystem_PlaybackState_Seed {
        fields {
            pub x: u32,
            pub y: u32,
            pub z: u32,
            pub w: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Seed4")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Seed4", feature = "UnityEngine+ParticleSystem+PlaybackState+Seed4")]
    struct ParticleSystem_PlaybackState_Seed4 {
        fields {
            pub x: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
            pub y: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
            pub z: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
            pub w: crate::UnityEngine::ParticleSystem_PlaybackState_Seed,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Shape")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Shape", feature = "UnityEngine+ParticleSystem+PlaybackState+Shape")]
    struct ParticleSystem_PlaybackState_Shape {
        fields {
            pub m_Random: crate::UnityEngine::ParticleSystem_PlaybackState_Seed4,
            pub m_RadiusTimer: f32,
            pub m_RadiusTimerPrev: f32,
            pub m_ArcTimer: f32,
            pub m_ArcTimerPrev: f32,
            pub m_MeshSpawnTimer: f32,
            pub m_MeshSpawnTimerPrev: f32,
            pub m_OrderedMeshVertexIndex: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+PlaybackState+Trail")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/PlaybackState/Trail", feature = "UnityEngine+ParticleSystem+PlaybackState+Trail")]
    struct ParticleSystem_PlaybackState_Trail {
        fields {
            pub m_Timer: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+RotationBySpeedModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/RotationBySpeedModule", feature = "UnityEngine+ParticleSystem+RotationBySpeedModule")]
    struct ParticleSystem_RotationBySpeedModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+RotationOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/RotationOverLifetimeModule", feature = "UnityEngine+ParticleSystem+RotationOverLifetimeModule")]
    struct ParticleSystem_RotationOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+ShapeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/ShapeModule", feature = "UnityEngine+ParticleSystem+ShapeModule")]
    struct ParticleSystem_ShapeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
            inst fn get_meshRenderer() -> __il::Gc<crate::UnityEngine::MeshRenderer>;
            static fn get_meshRenderer_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_ShapeModule>) -> crate::System::IntPtr;
            inst fn set_meshRenderer(value: __il::Gc<crate::UnityEngine::MeshRenderer>);
            static fn set_meshRenderer_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_ShapeModule>, value: crate::System::IntPtr);
            inst fn set_rotation(value: crate::UnityEngine::Vector3);
            static fn set_rotation_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_ShapeModule>, value: __il::ByRef<crate::UnityEngine::Vector3>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+SizeBySpeedModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/SizeBySpeedModule", feature = "UnityEngine+ParticleSystem+SizeBySpeedModule")]
    struct ParticleSystem_SizeBySpeedModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+SizeOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/SizeOverLifetimeModule", feature = "UnityEngine+ParticleSystem+SizeOverLifetimeModule")]
    struct ParticleSystem_SizeOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+SubEmittersModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/SubEmittersModule", feature = "UnityEngine+ParticleSystem+SubEmittersModule")]
    struct ParticleSystem_SubEmittersModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn GetSubEmitterSystem(index: i32) -> __il::Gc<crate::UnityEngine::ParticleSystem>;
            static fn GetSubEmitterSystem_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::ParticleSystem_SubEmittersModule>, index: i32) -> crate::System::IntPtr;
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
            inst fn get_subEmittersCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+TextureSheetAnimationModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/TextureSheetAnimationModule", feature = "UnityEngine+ParticleSystem+TextureSheetAnimationModule")]
    struct ParticleSystem_TextureSheetAnimationModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+TrailModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/TrailModule", feature = "UnityEngine+ParticleSystem+TrailModule")]
    struct ParticleSystem_TrailModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+Trails")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/Trails", feature = "UnityEngine+ParticleSystem+Trails")]
    struct ParticleSystem_Trails {
        fields {
            pub positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub frontPositions: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub backPositions: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub positionCounts: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub textureOffsets: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub maxTrailCount: i32,
            pub maxPositionsPerTrailCount: i32,
        }
        methods {
            inst fn Allocate();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+TriggerModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/TriggerModule", feature = "UnityEngine+ParticleSystem+TriggerModule")]
    struct ParticleSystem_TriggerModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystem+VelocityOverLifetimeModule")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystem/VelocityOverLifetimeModule", feature = "UnityEngine+ParticleSystem+VelocityOverLifetimeModule")]
    struct ParticleSystem_VelocityOverLifetimeModule {
        fields {
            pub m_ParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            inst fn _ctor(particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>) = ".ctor";
        }
    }
}
