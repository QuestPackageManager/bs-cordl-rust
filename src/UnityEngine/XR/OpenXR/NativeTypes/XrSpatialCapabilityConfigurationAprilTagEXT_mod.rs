#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct XrSpatialCapabilityConfigurationAprilTagEXT {
    pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
    pub _next_k__BackingField: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub _capability_k__BackingField:
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
    pub _enabledComponentCount_k__BackingField: u32,
    pub _enabledComponents_k__BackingField:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub _aprilDict_k__BackingField:
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.XR.OpenXR.NativeTypes";
    const CLASS_NAME: &'static str = "XrSpatialCapabilityConfigurationAprilTagEXT";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.XR.OpenXR.NativeTypes",
                "XrSpatialCapabilityConfigurationAprilTagEXT",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.XR.OpenXR.NativeTypes",
                    "XrSpatialCapabilityConfigurationAprilTagEXT"
                )
            })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT")]
impl crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT {
    pub fn _ctor_Il2CppObject_NativeArray_1_ReadOnly_XrSpatialMarkerAprilTagDictEXT4(
        &mut self,
        next: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
        >,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (next, enabledComponents, aprilDict))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_Il2CppObject_NativeArray_1_XrSpatialMarkerAprilTagDictEXT2(
        &mut self,
        next: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        enabledComponents: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
        >,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (next, enabledComponents, aprilDict))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_Il2CppObject_u32_Il2CppObject_XrSpatialMarkerAprilTagDictEXT0(
        &mut self,
        next: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        enabledComponentCount: u32,
        enabledComponents: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            4usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (next, enabledComponentCount, enabledComponents, aprilDict),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_NativeArray_1_ReadOnly_XrSpatialMarkerAprilTagDictEXT5(
        &mut self,
        enabledComponents: crate::Unity::Collections::NativeArray_1_ReadOnly<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
        >,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::Unity::Collections::NativeArray_1_ReadOnly<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (enabledComponents, aprilDict))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_NativeArray_1_XrSpatialMarkerAprilTagDictEXT3(
        &mut self,
        enabledComponents: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
        >,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::Unity::Collections::NativeArray_1<
                                    crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialComponentTypeEXT,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (enabledComponents, aprilDict))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_u32_Il2CppObject_XrSpatialMarkerAprilTagDictEXT1(
        &mut self,
        enabledComponentCount: u32,
        enabledComponents: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        aprilDict: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                u32,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppObject,
                                >,
                                crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (enabledComponentCount, enabledComponents, aprilDict))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_aprilDict(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT,
                            0usize,
                        >("get_aprilDict")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_aprilDict", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialMarkerAprilTagDictEXT = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_capability(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT,
                            0usize,
                        >("get_capability")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_capability", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_enabledComponentCount(&mut self) -> quest_hook::libil2cpp::Result<u32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), u32, 0usize>("get_enabledComponentCount")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_enabledComponentCount",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: u32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_enabledComponents(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            0usize,
                        >("get_enabledComponents")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_enabledComponents", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_next(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            0usize,
                        >("get_next")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_next", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_type(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
                            0usize,
                        >("get_type")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_type", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT")]
impl AsRef<crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT,
    >
{
    fn as_ref(
        &self,
    ) -> &crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialCapabilityConfigurationAprilTagEXT")]
impl AsMut<crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityConfigurationAprilTagEXT,
    >
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::UnityEngine::XR::OpenXR::NativeTypes::ISpatialCapabilityConfiguration {
        unsafe { std::mem::transmute(self) }
    }
}
