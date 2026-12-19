#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct VFXSpaceableBinder {
    __cordl_parent: crate::UnityEngine::VFX::Utility::VFXBinderBase,
    pub Space: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace,
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.VFX.Utility";
    const CLASS_NAME: &'static str = "VFXSpaceableBinder";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.VFX.Utility",
                "VFXSpaceableBinder",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.VFX.Utility", "VFXSpaceableBinder"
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
#[cfg(feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder")]
impl std::ops::Deref for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder {
    type Target = crate::UnityEngine::VFX::Utility::VFXBinderBase;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder")]
impl std::ops::DerefMut for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder")]
impl crate::UnityEngine::VFX::Utility::VFXSpaceableBinder {
    #[cfg(feature = "UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
    pub type BinderSpace = crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace;
    pub fn ApplySpacePosition(
        &mut self,
        component: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
        targetProperty: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::Utility::ExposedProperty,
        >,
        sourceWorldPosition: crate::UnityEngine::Vector3,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::Utility::ExposedProperty,
                            >,
                            crate::UnityEngine::Vector3,
                        ), (), crate::UnityEngine::Vector3, 3usize>(
                            "ApplySpacePosition"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ApplySpacePosition",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (component, targetProperty, sourceWorldPosition))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ApplySpacePositionNormal(
        &mut self,
        component: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
        targetProperty: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::Utility::ExposedProperty,
        >,
        sourceTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        position: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
        normal: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::Utility::ExposedProperty,
                            >,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ApplySpacePositionNormal"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ApplySpacePositionNormal",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (component, targetProperty, sourceTransform, position, normal),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ApplySpaceTRS(
        &mut self,
        component: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
        targetProperty: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::Utility::ExposedProperty,
        >,
        sourceTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        position: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
        eulerAngles: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
        scale: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::Utility::ExposedProperty,
                            >,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "ApplySpaceTRS"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ApplySpaceTRS",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    component,
                    targetProperty,
                    sourceTransform,
                    position,
                    eulerAngles,
                    scale,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn ApplySpaceTS(
        &mut self,
        component: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
        targetProperty: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::Utility::ExposedProperty,
        >,
        sourceTransform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
        position: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
        scale: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::Utility::ExposedProperty,
                            >,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::Vector3>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(
                            "ApplySpaceTS"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ApplySpaceTS",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (component, targetProperty, sourceTransform, position, scale),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn GetTargetSpace(
        &mut self,
        component: quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
        targetProperty: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::VFX::Utility::ExposedProperty,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::VFX::VFXSpace> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::VFX::VisualEffect>,
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::VFX::Utility::ExposedProperty,
                            >,
                        ), (), crate::UnityEngine::VFX::VFXSpace, 2usize>(
                            "GetTargetSpace"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetTargetSpace",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::VFX::VFXSpace =
            unsafe { cordl_method_info.invoke_unchecked(self, (component, targetProperty))? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum VFXSpaceableBinder_BinderSpace {
    #[cfg_attr(feature = "derive_Default", default)]
    Automatic = 0i32,
    Local = 2i32,
    World = 1i32,
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.VFX.Utility";
    const CLASS_NAME: &'static str = "VFXSpaceableBinder/BinderSpace";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.VFX.Utility",
                "VFXSpaceableBinder/BinderSpace",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.VFX.Utility", "VFXSpaceableBinder/BinderSpace"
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
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace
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
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace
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
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace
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
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSpaceableBinder+BinderSpace")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::VFX::Utility::VFXSpaceableBinder_BinderSpace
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
