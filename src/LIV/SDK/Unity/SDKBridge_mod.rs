use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKBridge")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKBridge", feature = "LIV+SDK+Unity+SDKBridge")]
    class SDKBridge: __il::Il2CppObject {
        types {
            #[cfg(feature = "LIV+SDK+Unity+SDKBridge+SDKInjection_1")]
            pub SDKInjection_1<T> = crate::LIV::SDK::Unity::SDKBridge_SDKInjection_1<T>;
        }
        methods {
            static fn AddObjectToChannel(slot: i32, obj: crate::System::IntPtr, objectsize: i32, tag: u64) -> i32;
            static fn AddObjectToCompositorChannel(slot: i32, obj: crate::System::IntPtr, objectsize: i32, tag: u64) -> i32;
            static fn AddObjectToFrame(obj: crate::System::IntPtr, objectsize: i32, tag: u64) -> i32;
            static fn AddString(tag: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, slot: i32);
            static fn AddStringToChannel(slot: i32, str: crate::System::IntPtr, length: i32, tag: u64) -> i32;
            static fn AddStructToFrame<T>(mystruct: __il::ByRefMut<T>, tag: u64);
            static fn AddStructToGlobalChannel<T>(mystruct: __il::ByRefMut<T>, channel: i32, tag: u64) -> i32;
            static fn AddStructToLocalChannel<T>(mystruct: __il::ByRefMut<T>, channel: i32, tag: u64) -> i32;
            static fn AddTexture_SDKTexture1(texture: crate::LIV::SDK::Unity::SDKTexture) = "AddTexture";
            static fn AddTexture_u64_0(texture: crate::LIV::SDK::Unity::SDKTexture, tag: u64) = "AddTexture";
            static fn CreateFrame(frame: crate::LIV::SDK::Unity::SDKOutputFrame);
            static fn GetChannelObject(slot: i32, tag: u64, timestamp: u64) -> crate::System::IntPtr;
            static fn GetCompositorChannelObject(slot: i32, tag: u64, timestamp: u64) -> crate::System::IntPtr;
            static fn GetCurrentTime() -> u64;
            static fn GetCurrentTimeTicks() -> u64;
            static fn GetIsCaptureActive() -> bool;
            static fn GetObjectTime(objectptr: crate::System::IntPtr) -> u64;
            static fn GetObjectTimeStamp(obj: crate::System::IntPtr) -> u64;
            static fn GetRenderEventFunc() -> crate::System::IntPtr;
            static fn GetResolution(sdkResolution: __il::ByRefMut<crate::LIV::SDK::Unity::SDKResolution>) -> bool;
            static fn GetStructFromGlobalChannel<T>(mystruct: __il::ByRefMut<T>, channel: i32, tag: u64) -> bool;
            static fn GetStructFromLocalChannel<T>(mystruct: __il::ByRefMut<T>, channel: i32, tag: u64) -> bool;
            static fn GetViewfinderTexture() -> crate::LIV::SDK::Unity::SDKTexture;
            static fn GetViewportTexture() -> crate::System::IntPtr;
            static fn IssuePluginEvent();
            static fn SetGroundPlane(groundPlane: crate::LIV::SDK::Unity::SDKPlane);
            static fn SubmitApplicationOutput(applicationOutput: crate::LIV::SDK::Unity::SDKApplicationOutput);
            static fn Tag(str: __il::Gc<__il::Il2CppString>) -> u64;
            static fn UpdateInputFrame(setframe: __il::ByRefMut<crate::LIV::SDK::Unity::SDKInputFrame>) -> bool;
            static fn addtexture(sourcetexture: crate::System::IntPtr, tag: u64) -> i32;
            static fn get_IsActive() -> bool;
            static fn updatinputframe(InputFrame: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKBridge+SDKInjection_1")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKBridge/SDKInjection`1", feature = "LIV+SDK+Unity+SDKBridge+SDKInjection_1")]
    struct SDKBridge_SDKInjection_1<T> {
        fields {
            pub active: bool,
            pub action: __il::Gc<crate::System::Action>,
            pub data: T,
        }
    }
}
