#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct HierarchyCommandList {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub m_Ptr: crate::System::IntPtr,
    pub m_IsOwner: bool,
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList")]
unsafe impl quest_hook::libil2cpp::Type for crate::Unity::Hierarchy::HierarchyCommandList {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Hierarchy";
    const CLASS_NAME: &'static str = "HierarchyCommandList";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("Unity.Hierarchy", "HierarchyCommandList")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "Unity.Hierarchy", "HierarchyCommandList"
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
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList")]
impl std::ops::Deref for crate::Unity::Hierarchy::HierarchyCommandList {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList")]
impl std::ops::DerefMut for crate::Unity::Hierarchy::HierarchyCommandList {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList")]
impl crate::Unity::Hierarchy::HierarchyCommandList {
    #[cfg(feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
    pub type BindingsMarshaller = crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller;
    pub fn CreateCommandList(
        nativePtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            crate::System::IntPtr,
                            1usize,
                        >("CreateCommandList")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CreateCommandList", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), (nativePtr))? };
        Ok(__cordl_ret.into())
    }
    pub fn Destroy(
        nativePtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("Destroy")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Destroy", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (nativePtr))? };
        Ok(__cordl_ret.into())
    }
    pub fn Dispose_0(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Dispose")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Dispose",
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
    pub fn Dispose__cordl_bool1(
        &mut self,
        disposing: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(bool), (), quest_hook::libil2cpp::Void, 1usize>("Dispose")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Dispose",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (disposing))? };
        Ok(__cordl_ret.into())
    }
    pub fn Finalize(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 1u16, "Finalize")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn FromIntPtr(
        handlePtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::Unity::Hierarchy::HierarchyCommandList>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::Unity::Hierarchy::HierarchyCommandList,
                            >,
                            1usize,
                        >("FromIntPtr")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "FromIntPtr", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::Unity::Hierarchy::HierarchyCommandList> =
            unsafe { cordl_method_info.invoke_unchecked((), (handlePtr))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        nativePtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(crate::System::IntPtr), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (nativePtr))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        nativePtr: crate::System::IntPtr,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::System::IntPtr),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (nativePtr))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Hierarchy::HierarchyCommandList {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::Unity::Hierarchy::HierarchyCommandList {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList")]
impl AsRef<crate::System::IDisposable> for crate::Unity::Hierarchy::HierarchyCommandList {
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList")]
impl AsMut<crate::System::IDisposable> for crate::Unity::Hierarchy::HierarchyCommandList {
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct HierarchyCommandList_BindingsMarshaller {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.Hierarchy";
    const CLASS_NAME: &'static str = "HierarchyCommandList/BindingsMarshaller";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Unity.Hierarchy",
                "HierarchyCommandList/BindingsMarshaller",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Unity.Hierarchy", "HierarchyCommandList/BindingsMarshaller"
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
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
impl std::ops::Deref for crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
impl std::ops::DerefMut for crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
impl crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller {
    pub fn ConvertToUnmanaged(
        cmdList: quest_hook::libil2cpp::Gc<crate::Unity::Hierarchy::HierarchyCommandList>,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::Gc<
                                crate::Unity::Hierarchy::HierarchyCommandList,
                            >), (), crate::System::IntPtr, 1usize>(
                                "ConvertToUnmanaged"
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "ConvertToUnmanaged",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::System::IntPtr =
            unsafe { cordl_method_info.invoke_unchecked((), (cmdList))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyCommandList+BindingsMarshaller")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::Hierarchy::HierarchyCommandList_BindingsMarshaller
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
