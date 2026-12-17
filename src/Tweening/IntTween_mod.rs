#[cfg(feature = "cordl_class_Tweening+IntTween")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct IntTween {
    __cordl_parent: crate::Tweening::Tween_1<i32>,
    pub _roundingType: crate::Tweening::IntTween_RoundingType,
}
#[cfg(feature = "cordl_class_Tweening+IntTween")]
unsafe impl quest_hook::libil2cpp::Type for crate::Tweening::IntTween {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Tweening";
    const CLASS_NAME: &'static str = "IntTween";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Tweening", "IntTween")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "Tweening", "IntTween"))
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
#[cfg(feature = "Tweening+IntTween")]
impl std::ops::Deref for crate::Tweening::IntTween {
    type Target = crate::Tweening::Tween_1<i32>;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Tweening+IntTween")]
impl std::ops::DerefMut for crate::Tweening::IntTween {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Tweening+IntTween")]
impl crate::Tweening::IntTween {
    #[cfg(feature = "Tweening+IntTween+RoundingType")]
    pub type RoundingType = crate::Tweening::IntTween_RoundingType;
    pub fn GetValue(&mut self, t: f32) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 6u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 6u16, "GetValue")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, (t))? };
        Ok(__cordl_ret.into())
    }
    pub fn New_0() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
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
    pub fn New_i32_i32_Action_1_f32_AnimationCurve_IntTween_RoundingType_f32_2(
        fromValue: i32,
        toValue: i32,
        onUpdate: quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
        duration: f32,
        animationCurve: quest_hook::libil2cpp::Gc<crate::UnityEngine::AnimationCurve>,
        roundingType: crate::Tweening::IntTween_RoundingType,
        delay: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        i32,
                        i32,
                        quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
                        f32,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::AnimationCurve>,
                        crate::Tweening::IntTween_RoundingType,
                        f32,
                    ), (), (), 7usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (
                    fromValue,
                    toValue,
                    onUpdate,
                    duration,
                    animationCurve,
                    roundingType,
                    delay,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn New_i32_i32_Action_1_f32_EaseType_IntTween_RoundingType_f32_1(
        fromValue: i32,
        toValue: i32,
        onUpdate: quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
        duration: f32,
        easeType: crate::GlobalNamespace::EaseType,
        roundingType: crate::Tweening::IntTween_RoundingType,
        delay: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        i32,
                        i32,
                        quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
                        f32,
                        crate::GlobalNamespace::EaseType,
                        crate::Tweening::IntTween_RoundingType,
                        f32,
                    ), (), (), 7usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (
                    fromValue,
                    toValue,
                    onUpdate,
                    duration,
                    easeType,
                    roundingType,
                    delay,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor_0(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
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
    pub fn _ctor_i32_i32_Action_1_f32_AnimationCurve_IntTween_RoundingType_f32_2(
        &mut self,
        fromValue: i32,
        toValue: i32,
        onUpdate: quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
        duration: f32,
        animationCurve: quest_hook::libil2cpp::Gc<crate::UnityEngine::AnimationCurve>,
        roundingType: crate::Tweening::IntTween_RoundingType,
        delay: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
                            f32,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::AnimationCurve>,
                            crate::Tweening::IntTween_RoundingType,
                            f32,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    fromValue,
                    toValue,
                    onUpdate,
                    duration,
                    animationCurve,
                    roundingType,
                    delay,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_i32_i32_Action_1_f32_EaseType_IntTween_RoundingType_f32_1(
        &mut self,
        fromValue: i32,
        toValue: i32,
        onUpdate: quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
        duration: f32,
        easeType: crate::GlobalNamespace::EaseType,
        roundingType: crate::Tweening::IntTween_RoundingType,
        delay: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            i32,
                            i32,
                            quest_hook::libil2cpp::Gc<crate::System::Action_1<i32>>,
                            f32,
                            crate::GlobalNamespace::EaseType,
                            crate::Tweening::IntTween_RoundingType,
                            f32,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    fromValue,
                    toValue,
                    onUpdate,
                    duration,
                    easeType,
                    roundingType,
                    delay,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Tweening+IntTween")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::Tweening::IntTween {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Tweening+IntTween")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::Tweening::IntTween {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum IntTween_RoundingType {
    #[cfg_attr(feature = "derive_Default", default)]
    Ceil = 2i32,
    Floor = 0i32,
    Round = 1i32,
}
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
unsafe impl quest_hook::libil2cpp::Type for crate::Tweening::IntTween_RoundingType {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "Tweening";
    const CLASS_NAME: &'static str = "IntTween/RoundingType";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Tweening", "IntTween/RoundingType")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "Tweening", "IntTween/RoundingType")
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
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
unsafe impl quest_hook::libil2cpp::Argument for crate::Tweening::IntTween_RoundingType {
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
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::Tweening::IntTween_RoundingType {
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
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
unsafe impl quest_hook::libil2cpp::Returned for crate::Tweening::IntTween_RoundingType {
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
#[cfg(feature = "cordl_class_Tweening+IntTween+RoundingType")]
unsafe impl quest_hook::libil2cpp::Return for crate::Tweening::IntTween_RoundingType {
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
