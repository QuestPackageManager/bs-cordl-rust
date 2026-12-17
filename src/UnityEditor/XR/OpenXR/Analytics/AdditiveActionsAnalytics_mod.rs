#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AdditiveActionsAnalytics {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEditor.XR.OpenXR.Analytics";
    const CLASS_NAME: &'static str = "AdditiveActionsAnalytics";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEditor.XR.OpenXR.Analytics",
                "AdditiveActionsAnalytics",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEditor.XR.OpenXR.Analytics", "AdditiveActionsAnalytics"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
impl std::ops::Deref for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
impl std::ops::DerefMut for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
impl crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics {
    pub const kEventName: &'static str = "xr_additive_playmode_usage";
    pub const kMaxItems: i32 = 1000i32;
    pub const kMaxPerHour: i32 = 1000i32;
    pub const kVendorKey: &'static str = "unity.xr.openxr";
    pub const kVersion: i32 = 1i32;
    #[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
    pub type Payload = crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload;
    pub fn Send(
        additiveProfileName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        augmentedProfiles: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
        additiveActionNames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>("Send")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Send",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (additiveProfileName, augmentedProfiles, additiveActionNames),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct AdditiveActionsAnalytics_Payload {
    pub additive_profile_name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub augmented_profiles: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
    pub additive_action_names: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEditor.XR.OpenXR.Analytics";
    const CLASS_NAME: &'static str = "AdditiveActionsAnalytics/Payload";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEditor.XR.OpenXR.Analytics",
                "AdditiveActionsAnalytics/Payload",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEditor.XR.OpenXR.Analytics", "AdditiveActionsAnalytics/Payload"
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
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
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
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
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
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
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
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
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
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
impl crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload {}
