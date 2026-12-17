#[cfg(feature = "cordl_class_CubicBezierHelper")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct CubicBezierHelper {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_CubicBezierHelper")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::CubicBezierHelper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CubicBezierHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CubicBezierHelper")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "CubicBezierHelper"))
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
#[cfg(feature = "CubicBezierHelper")]
impl std::ops::Deref for crate::GlobalNamespace::CubicBezierHelper {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "CubicBezierHelper")]
impl std::ops::DerefMut for crate::GlobalNamespace::CubicBezierHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "CubicBezierHelper")]
impl crate::GlobalNamespace::CubicBezierHelper {
    pub fn EstimateCurveLength(
        p0: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        p1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        p2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        p3: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                        ), (), f32, 4usize>("EstimateCurveLength")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EstimateCurveLength",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (p0, p1, p2, p3))? };
        Ok(__cordl_ret.into())
    }
    pub fn EvaluateCurve(
        a1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        a2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        t: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            f32,
                        ), (), crate::UnityEngine::Vector3, 5usize>(
                            "EvaluateCurve"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EvaluateCurve",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (a1, c1, c2, a2, t))? };
        Ok(__cordl_ret.into())
    }
    pub fn EvaluateCurveDerivative(
        a1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        a2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        t: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            f32,
                        ), (), crate::UnityEngine::Vector3, 5usize>(
                            "EvaluateCurveDerivative"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EvaluateCurveDerivative",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (a1, c1, c2, a2, t))? };
        Ok(__cordl_ret.into())
    }
    pub fn EvaluateCurveSecondDerivative(
        a1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        a2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        t: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            f32,
                        ), (), crate::UnityEngine::Vector3, 5usize>(
                            "EvaluateCurveSecondDerivative"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "EvaluateCurveSecondDerivative",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (a1, c1, c2, a2, t))? };
        Ok(__cordl_ret.into())
    }
    pub fn Normal(
        a1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c1: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        c2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        a2: quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
        t: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            quest_hook::libil2cpp::ByRef<crate::UnityEngine::Vector3>,
                            f32,
                        ), (), crate::UnityEngine::Vector3, 5usize>("Normal")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Normal",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (a1, c1, c2, a2, t))? };
        Ok(__cordl_ret.into())
    }
    pub fn SplitCurve(
        points: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>,
        >,
        t: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::System::Collections::Generic::List_1<
                                    crate::UnityEngine::Vector3,
                                >,
                            >,
                            f32,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SplitCurve"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SplitCurve",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (points, t))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_CubicBezierHelper")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::CubicBezierHelper {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_CubicBezierHelper")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::CubicBezierHelper {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
