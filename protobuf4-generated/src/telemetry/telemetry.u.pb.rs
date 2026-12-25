const _: () = ::protobuf::__internal::assert_compatible_gencode_version("0.36.2-release");
// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut prost__telemetry__Tag_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct Tag {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<Tag>
}

impl ::protobuf::Message for Tag {
  type MessageView<'msg> = TagView<'msg>;
  type MessageMut<'msg> = TagMut<'msg>;
}

impl ::std::default::Default for Tag {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for Tag {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `Tag` is `Sync` because it does not implement interior mutability.
//    Neither does `TagMut`.
unsafe impl ::std::marker::Sync for Tag {}

// SAFETY:
// - `Tag` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl ::std::marker::Send for Tag {}

impl ::protobuf::Proxied for Tag {
  type View<'msg> = TagView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for Tag {}

impl ::protobuf::MutProxied for Tag {
  type Mut<'msg> = TagMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct TagView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, Tag>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TagView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for TagView<'msg> {
  type Message = Tag;
}

impl ::std::fmt::Debug for TagView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for TagView<'_> {
  fn default() -> TagView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, Tag>> for TagView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, Tag>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TagView<'msg> {

  pub fn to_owned(&self) -> Tag {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // key: optional string
  pub fn key(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        0, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

  // value: optional string
  pub fn value(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

}

// SAFETY:
// - `TagView` is `Sync` because it does not support mutation.
unsafe impl ::std::marker::Sync for TagView<'_> {}

// SAFETY:
// - `TagView` is `Send` because while its alive a `TagMut` cannot.
// - `TagView` does not use thread-local data.
unsafe impl ::std::marker::Send for TagView<'_> {}

impl<'msg> ::protobuf::AsView for TagView<'msg> {
  type Proxied = Tag;
  fn as_view(&self) -> ::protobuf::View<'msg, Tag> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TagView<'msg> {
  fn into_view<'shorter>(self) -> TagView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<Tag> for TagView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> Tag {
    let mut dst = Tag::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<Tag> for TagMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> Tag {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::EntityType for Tag {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TagView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TagMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct TagMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, Tag>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TagMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for TagMut<'msg> {
  type Message = Tag;
}

impl ::std::fmt::Debug for TagMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, Tag>> for TagMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, Tag>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TagMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, Tag> {
    self.inner.reborrow()
  }

  pub fn to_owned(&self) -> Tag {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // key: optional string
  pub fn key(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        0, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_key(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val);
    }
  }

  // value: optional string
  pub fn value(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_value(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        1,
        val);
    }
  }

}

// SAFETY:
// - `TagMut` does not perform any shared mutation.
unsafe impl ::std::marker::Send for TagMut<'_> {}

// SAFETY:
// - `TagMut` does not perform any shared mutation.
unsafe impl ::std::marker::Sync for TagMut<'_> {}

impl<'msg> ::protobuf::AsView for TagMut<'msg> {
  type Proxied = Tag;
  fn as_view(&self) -> ::protobuf::View<'_, Tag> {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TagMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, Tag>
  where
      'msg: 'shorter {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::AsMut for TagMut<'msg> {
  type MutProxied = Tag;
  fn as_mut(&mut self) -> TagMut<'msg> {
    self.inner.reborrow().into()
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for TagMut<'msg> {
  fn into_mut<'shorter>(self) -> TagMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl Tag {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, Tag> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> TagView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> TagMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // key: optional string
  pub fn key(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        0, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_key(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        val);
    }
  }

  // value: optional string
  pub fn value(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_value(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        1,
        val);
    }
  }

}  // impl Tag

impl ::std::ops::Drop for Tag {
  #[inline]
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for Tag {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for Tag {
  type Proxied = Self;
  fn as_view(&self) -> TagView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for Tag {
  type MutProxied = Self;
  fn as_mut(&mut self) -> TagMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for Tag {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::telemetry_proto::prost__telemetry__Tag_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$M1P1P");
        ::protobuf::__internal::runtime::link_mini_table(
            super::telemetry_proto::prost__telemetry__Tag_msg_init.0, &[], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::telemetry_proto::prost__telemetry__Tag_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for Tag {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for Tag {
  type Msg = Tag;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<Tag> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for Tag {
  type Msg = Tag;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<Tag> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for TagMut<'_> {
  type Msg = Tag;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<Tag> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TagMut<'_> {
  type Msg = Tag;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<Tag> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TagView<'_> {
  type Msg = Tag;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<Tag> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for TagMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut prost__telemetry__SpanEvent_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct SpanEvent {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<SpanEvent>
}

impl ::protobuf::Message for SpanEvent {
  type MessageView<'msg> = SpanEventView<'msg>;
  type MessageMut<'msg> = SpanEventMut<'msg>;
}

impl ::std::default::Default for SpanEvent {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for SpanEvent {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `SpanEvent` is `Sync` because it does not implement interior mutability.
//    Neither does `SpanEventMut`.
unsafe impl ::std::marker::Sync for SpanEvent {}

// SAFETY:
// - `SpanEvent` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl ::std::marker::Send for SpanEvent {}

impl ::protobuf::Proxied for SpanEvent {
  type View<'msg> = SpanEventView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for SpanEvent {}

impl ::protobuf::MutProxied for SpanEvent {
  type Mut<'msg> = SpanEventMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct SpanEventView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, SpanEvent>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for SpanEventView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for SpanEventView<'msg> {
  type Message = SpanEvent;
}

impl ::std::fmt::Debug for SpanEventView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for SpanEventView<'_> {
  fn default() -> SpanEventView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, SpanEvent>> for SpanEventView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, SpanEvent>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> SpanEventView<'msg> {

  pub fn to_owned(&self) -> SpanEvent {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // offset_ns: optional int64
  pub fn offset_ns(self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        0, (0i64).into()
      ).try_into().unwrap()
    }
  }

  // name: optional string
  pub fn name(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

  // dropped: optional bool
  pub fn dropped(self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        2, (false).into()
      ).try_into().unwrap()
    }
  }

  // measurement: optional double
  pub fn has_measurement(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(3)
    }
  }
  pub fn measurement_opt(self) -> ::std::option::Option<f64> {
    self.has_measurement().then(|| self.measurement())
  }
  pub fn measurement(self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        3, (0f64).into()
      ).try_into().unwrap()
    }
  }

}

// SAFETY:
// - `SpanEventView` is `Sync` because it does not support mutation.
unsafe impl ::std::marker::Sync for SpanEventView<'_> {}

// SAFETY:
// - `SpanEventView` is `Send` because while its alive a `SpanEventMut` cannot.
// - `SpanEventView` does not use thread-local data.
unsafe impl ::std::marker::Send for SpanEventView<'_> {}

impl<'msg> ::protobuf::AsView for SpanEventView<'msg> {
  type Proxied = SpanEvent;
  fn as_view(&self) -> ::protobuf::View<'msg, SpanEvent> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for SpanEventView<'msg> {
  fn into_view<'shorter>(self) -> SpanEventView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<SpanEvent> for SpanEventView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> SpanEvent {
    let mut dst = SpanEvent::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<SpanEvent> for SpanEventMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> SpanEvent {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::EntityType for SpanEvent {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}

impl<'msg> ::protobuf::__internal::EntityType for SpanEventView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::EntityType for SpanEventMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct SpanEventMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, SpanEvent>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for SpanEventMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for SpanEventMut<'msg> {
  type Message = SpanEvent;
}

impl ::std::fmt::Debug for SpanEventMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, SpanEvent>> for SpanEventMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, SpanEvent>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> SpanEventMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, SpanEvent> {
    self.inner.reborrow()
  }

  pub fn to_owned(&self) -> SpanEvent {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // offset_ns: optional int64
  pub fn offset_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        0, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_offset_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        0, val.into()
      )
    }
  }

  // name: optional string
  pub fn name(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_name(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        1,
        val);
    }
  }

  // dropped: optional bool
  pub fn dropped(&self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        2, (false).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_dropped(&mut self, val: bool) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_bool_at_index(
        2, val.into()
      )
    }
  }

  // measurement: optional double
  pub fn has_measurement(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(3)
    }
  }
  pub fn clear_measurement(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        3
      );
    }
  }
  pub fn measurement_opt(&self) -> ::std::option::Option<f64> {
    self.has_measurement().then(|| self.measurement())
  }
  pub fn measurement(&self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        3, (0f64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_measurement(&mut self, val: f64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f64_at_index(
        3, val.into()
      )
    }
  }

}

// SAFETY:
// - `SpanEventMut` does not perform any shared mutation.
unsafe impl ::std::marker::Send for SpanEventMut<'_> {}

// SAFETY:
// - `SpanEventMut` does not perform any shared mutation.
unsafe impl ::std::marker::Sync for SpanEventMut<'_> {}

impl<'msg> ::protobuf::AsView for SpanEventMut<'msg> {
  type Proxied = SpanEvent;
  fn as_view(&self) -> ::protobuf::View<'_, SpanEvent> {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for SpanEventMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, SpanEvent>
  where
      'msg: 'shorter {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::AsMut for SpanEventMut<'msg> {
  type MutProxied = SpanEvent;
  fn as_mut(&mut self) -> SpanEventMut<'msg> {
    self.inner.reborrow().into()
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for SpanEventMut<'msg> {
  fn into_mut<'shorter>(self) -> SpanEventMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl SpanEvent {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, SpanEvent> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> SpanEventView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> SpanEventMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // offset_ns: optional int64
  pub fn offset_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        0, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_offset_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        0, val.into()
      )
    }
  }

  // name: optional string
  pub fn name(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        1, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_name(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        1,
        val);
    }
  }

  // dropped: optional bool
  pub fn dropped(&self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        2, (false).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_dropped(&mut self, val: bool) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_bool_at_index(
        2, val.into()
      )
    }
  }

  // measurement: optional double
  pub fn has_measurement(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(3)
    }
  }
  pub fn clear_measurement(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        3
      );
    }
  }
  pub fn measurement_opt(&self) -> ::std::option::Option<f64> {
    self.has_measurement().then(|| self.measurement())
  }
  pub fn measurement(&self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        3, (0f64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_measurement(&mut self, val: f64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f64_at_index(
        3, val.into()
      )
    }
  }

}  // impl SpanEvent

impl ::std::ops::Drop for SpanEvent {
  #[inline]
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for SpanEvent {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for SpanEvent {
  type Proxied = Self;
  fn as_view(&self) -> SpanEventView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for SpanEvent {
  type MutProxied = Self;
  fn as_mut(&mut self) -> SpanEventMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for SpanEvent {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::telemetry_proto::prost__telemetry__SpanEvent_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$+P1X/P ");
        ::protobuf::__internal::runtime::link_mini_table(
            super::telemetry_proto::prost__telemetry__SpanEvent_msg_init.0, &[], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::telemetry_proto::prost__telemetry__SpanEvent_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for SpanEvent {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for SpanEvent {
  type Msg = SpanEvent;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<SpanEvent> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for SpanEvent {
  type Msg = SpanEvent;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<SpanEvent> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for SpanEventMut<'_> {
  type Msg = SpanEvent;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<SpanEvent> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for SpanEventMut<'_> {
  type Msg = SpanEvent;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<SpanEvent> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for SpanEventView<'_> {
  type Msg = SpanEvent;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<SpanEvent> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for SpanEventMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut prost__telemetry__TelemetryRecord_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct TelemetryRecord {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<TelemetryRecord>
}

impl ::protobuf::Message for TelemetryRecord {
  type MessageView<'msg> = TelemetryRecordView<'msg>;
  type MessageMut<'msg> = TelemetryRecordMut<'msg>;
}

impl ::std::default::Default for TelemetryRecord {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for TelemetryRecord {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `TelemetryRecord` is `Sync` because it does not implement interior mutability.
//    Neither does `TelemetryRecordMut`.
unsafe impl ::std::marker::Sync for TelemetryRecord {}

// SAFETY:
// - `TelemetryRecord` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl ::std::marker::Send for TelemetryRecord {}

impl ::protobuf::Proxied for TelemetryRecord {
  type View<'msg> = TelemetryRecordView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for TelemetryRecord {}

impl ::protobuf::MutProxied for TelemetryRecord {
  type Mut<'msg> = TelemetryRecordMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct TelemetryRecordView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryRecord>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TelemetryRecordView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for TelemetryRecordView<'msg> {
  type Message = TelemetryRecord;
}

impl ::std::fmt::Debug for TelemetryRecordView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for TelemetryRecordView<'_> {
  fn default() -> TelemetryRecordView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryRecord>> for TelemetryRecordView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryRecord>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TelemetryRecordView<'msg> {

  pub fn to_owned(&self) -> TelemetryRecord {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // trace_id: optional uint64
  pub fn trace_id(self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }

  // timestamp_ns: optional int64
  pub fn timestamp_ns(self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        1, (0i64).into()
      ).try_into().unwrap()
    }
  }

  // delta_ns: optional int64
  pub fn delta_ns(self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        2, (0i64).into()
      ).try_into().unwrap()
    }
  }

  // sequence: optional uint32
  pub fn sequence(self) -> u32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u32_at_index(
        3, (0u32).into()
      ).try_into().unwrap()
    }
  }

  // status_code: optional int32
  pub fn status_code(self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        4, (0i32).into()
      ).try_into().unwrap()
    }
  }

  // severity: optional enum prost.telemetry.Severity
  pub fn severity(self) -> super::telemetry_proto::Severity {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        5, (super::telemetry_proto::Severity::Trace).into()
      ).try_into().unwrap()
    }
  }

  // sampled: optional bool
  pub fn sampled(self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        6, (false).into()
      ).try_into().unwrap()
    }
  }

  // cpu_usage: optional double
  pub fn cpu_usage(self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        7, (0f64).into()
      ).try_into().unwrap()
    }
  }

  // latency_ms: optional float
  pub fn latency_ms(self) -> f32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f32_at_index(
        8, (0f32).into()
      ).try_into().unwrap()
    }
  }

  // service: optional string
  pub fn service(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        9, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

  // message: optional string
  pub fn message(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        10, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

  // error_detail: optional string
  pub fn has_error_detail(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(11)
    }
  }
  pub fn error_detail_opt(self) -> ::std::option::Option<&'msg ::protobuf::ProtoStr> {
    self.has_error_detail().then(|| self.error_detail())
  }
  pub fn error_detail(self) -> ::protobuf::View<'msg, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        11, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }

  // retry_after_ms: optional int64
  pub fn has_retry_after_ms(self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(12)
    }
  }
  pub fn retry_after_ms_opt(self) -> ::std::option::Option<i64> {
    self.has_retry_after_ms().then(|| self.retry_after_ms())
  }
  pub fn retry_after_ms(self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        12, (0i64).into()
      ).try_into().unwrap()
    }
  }

  // payload: optional bytes
  pub fn payload(self) -> ::protobuf::View<'msg, ::protobuf::ProtoBytes> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        13, (b"").into()
      )
    };
    unsafe { str_view.as_ref() }
  }

  // tags: repeated message prost.telemetry.Tag
  pub fn tags(self) -> ::protobuf::RepeatedView<'msg, super::telemetry_proto::Tag> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        14
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::Tag>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }

  // events: repeated message prost.telemetry.SpanEvent
  pub fn events(self) -> ::protobuf::RepeatedView<'msg, super::telemetry_proto::SpanEvent> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        15
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::SpanEvent>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }

}

// SAFETY:
// - `TelemetryRecordView` is `Sync` because it does not support mutation.
unsafe impl ::std::marker::Sync for TelemetryRecordView<'_> {}

// SAFETY:
// - `TelemetryRecordView` is `Send` because while its alive a `TelemetryRecordMut` cannot.
// - `TelemetryRecordView` does not use thread-local data.
unsafe impl ::std::marker::Send for TelemetryRecordView<'_> {}

impl<'msg> ::protobuf::AsView for TelemetryRecordView<'msg> {
  type Proxied = TelemetryRecord;
  fn as_view(&self) -> ::protobuf::View<'msg, TelemetryRecord> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TelemetryRecordView<'msg> {
  fn into_view<'shorter>(self) -> TelemetryRecordView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<TelemetryRecord> for TelemetryRecordView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> TelemetryRecord {
    let mut dst = TelemetryRecord::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<TelemetryRecord> for TelemetryRecordMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> TelemetryRecord {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::EntityType for TelemetryRecord {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TelemetryRecordView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TelemetryRecordMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct TelemetryRecordMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryRecord>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TelemetryRecordMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for TelemetryRecordMut<'msg> {
  type Message = TelemetryRecord;
}

impl ::std::fmt::Debug for TelemetryRecordMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryRecord>> for TelemetryRecordMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryRecord>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TelemetryRecordMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryRecord> {
    self.inner.reborrow()
  }

  pub fn to_owned(&self) -> TelemetryRecord {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // trace_id: optional uint64
  pub fn trace_id(&self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_trace_id(&mut self, val: u64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u64_at_index(
        0, val.into()
      )
    }
  }

  // timestamp_ns: optional int64
  pub fn timestamp_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        1, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_timestamp_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        1, val.into()
      )
    }
  }

  // delta_ns: optional int64
  pub fn delta_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        2, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_delta_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        2, val.into()
      )
    }
  }

  // sequence: optional uint32
  pub fn sequence(&self) -> u32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u32_at_index(
        3, (0u32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_sequence(&mut self, val: u32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u32_at_index(
        3, val.into()
      )
    }
  }

  // status_code: optional int32
  pub fn status_code(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        4, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_status_code(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        4, val.into()
      )
    }
  }

  // severity: optional enum prost.telemetry.Severity
  pub fn severity(&self) -> super::telemetry_proto::Severity {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        5, (super::telemetry_proto::Severity::Trace).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_severity(&mut self, val: super::telemetry_proto::Severity) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        5, val.into()
      )
    }
  }

  // sampled: optional bool
  pub fn sampled(&self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        6, (false).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_sampled(&mut self, val: bool) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_bool_at_index(
        6, val.into()
      )
    }
  }

  // cpu_usage: optional double
  pub fn cpu_usage(&self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        7, (0f64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_cpu_usage(&mut self, val: f64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f64_at_index(
        7, val.into()
      )
    }
  }

  // latency_ms: optional float
  pub fn latency_ms(&self) -> f32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f32_at_index(
        8, (0f32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_latency_ms(&mut self, val: f32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f32_at_index(
        8, val.into()
      )
    }
  }

  // service: optional string
  pub fn service(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        9, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_service(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        9,
        val);
    }
  }

  // message: optional string
  pub fn message(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        10, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_message(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        10,
        val);
    }
  }

  // error_detail: optional string
  pub fn has_error_detail(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(11)
    }
  }
  pub fn clear_error_detail(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        11
      );
    }
  }
  pub fn error_detail_opt(&self) -> ::std::option::Option<&'_ ::protobuf::ProtoStr> {
    self.has_error_detail().then(|| self.error_detail())
  }
  pub fn error_detail(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        11, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_error_detail(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        11,
        val);
    }
  }

  // retry_after_ms: optional int64
  pub fn has_retry_after_ms(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(12)
    }
  }
  pub fn clear_retry_after_ms(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        12
      );
    }
  }
  pub fn retry_after_ms_opt(&self) -> ::std::option::Option<i64> {
    self.has_retry_after_ms().then(|| self.retry_after_ms())
  }
  pub fn retry_after_ms(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        12, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_retry_after_ms(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        12, val.into()
      )
    }
  }

  // payload: optional bytes
  pub fn payload(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        13, (b"").into()
      )
    };
    unsafe { str_view.as_ref() }
  }
  pub fn set_payload(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_bytes_field(
        ::protobuf::AsMut::as_mut(self).inner,
        13,
        val);
    }
  }

  // tags: repeated message prost.telemetry.Tag
  pub fn tags(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::Tag> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        14
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::Tag>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn tags_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::Tag> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        14,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_tags(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::Tag>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        14,
        src);
    }
  }

  // events: repeated message prost.telemetry.SpanEvent
  pub fn events(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::SpanEvent> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        15
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::SpanEvent>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn events_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::SpanEvent> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        15,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_events(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::SpanEvent>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        15,
        src);
    }
  }

}

// SAFETY:
// - `TelemetryRecordMut` does not perform any shared mutation.
unsafe impl ::std::marker::Send for TelemetryRecordMut<'_> {}

// SAFETY:
// - `TelemetryRecordMut` does not perform any shared mutation.
unsafe impl ::std::marker::Sync for TelemetryRecordMut<'_> {}

impl<'msg> ::protobuf::AsView for TelemetryRecordMut<'msg> {
  type Proxied = TelemetryRecord;
  fn as_view(&self) -> ::protobuf::View<'_, TelemetryRecord> {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TelemetryRecordMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, TelemetryRecord>
  where
      'msg: 'shorter {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::AsMut for TelemetryRecordMut<'msg> {
  type MutProxied = TelemetryRecord;
  fn as_mut(&mut self) -> TelemetryRecordMut<'msg> {
    self.inner.reborrow().into()
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for TelemetryRecordMut<'msg> {
  fn into_mut<'shorter>(self) -> TelemetryRecordMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl TelemetryRecord {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, TelemetryRecord> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> TelemetryRecordView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> TelemetryRecordMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // trace_id: optional uint64
  pub fn trace_id(&self) -> u64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u64_at_index(
        0, (0u64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_trace_id(&mut self, val: u64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u64_at_index(
        0, val.into()
      )
    }
  }

  // timestamp_ns: optional int64
  pub fn timestamp_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        1, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_timestamp_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        1, val.into()
      )
    }
  }

  // delta_ns: optional int64
  pub fn delta_ns(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        2, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_delta_ns(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        2, val.into()
      )
    }
  }

  // sequence: optional uint32
  pub fn sequence(&self) -> u32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_u32_at_index(
        3, (0u32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_sequence(&mut self, val: u32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_u32_at_index(
        3, val.into()
      )
    }
  }

  // status_code: optional int32
  pub fn status_code(&self) -> i32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        4, (0i32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_status_code(&mut self, val: i32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        4, val.into()
      )
    }
  }

  // severity: optional enum prost.telemetry.Severity
  pub fn severity(&self) -> super::telemetry_proto::Severity {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i32_at_index(
        5, (super::telemetry_proto::Severity::Trace).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_severity(&mut self, val: super::telemetry_proto::Severity) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i32_at_index(
        5, val.into()
      )
    }
  }

  // sampled: optional bool
  pub fn sampled(&self) -> bool {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_bool_at_index(
        6, (false).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_sampled(&mut self, val: bool) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_bool_at_index(
        6, val.into()
      )
    }
  }

  // cpu_usage: optional double
  pub fn cpu_usage(&self) -> f64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f64_at_index(
        7, (0f64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_cpu_usage(&mut self, val: f64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f64_at_index(
        7, val.into()
      )
    }
  }

  // latency_ms: optional float
  pub fn latency_ms(&self) -> f32 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_f32_at_index(
        8, (0f32).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_latency_ms(&mut self, val: f32) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_f32_at_index(
        8, val.into()
      )
    }
  }

  // service: optional string
  pub fn service(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        9, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_service(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        9,
        val);
    }
  }

  // message: optional string
  pub fn message(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        10, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_message(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        10,
        val);
    }
  }

  // error_detail: optional string
  pub fn has_error_detail(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(11)
    }
  }
  pub fn clear_error_detail(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        11
      );
    }
  }
  pub fn error_detail_opt(&self) -> ::std::option::Option<&'_ ::protobuf::ProtoStr> {
    self.has_error_detail().then(|| self.error_detail())
  }
  pub fn error_detail(&self) -> ::protobuf::View<'_, ::protobuf::ProtoString> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        11, (b"").into()
      )
    };
    ::protobuf::ProtoStr::from_utf8_unchecked(unsafe { str_view.as_ref() })
  }
  pub fn set_error_detail(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoString>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_string_field(
        ::protobuf::AsMut::as_mut(self).inner,
        11,
        val);
    }
  }

  // retry_after_ms: optional int64
  pub fn has_retry_after_ms(&self) -> bool {
    unsafe {
      self.inner.ptr().has_field_at_index(12)
    }
  }
  pub fn clear_retry_after_ms(&mut self) {
    unsafe {
      self.inner.ptr().clear_field_at_index(
        12
      );
    }
  }
  pub fn retry_after_ms_opt(&self) -> ::std::option::Option<i64> {
    self.has_retry_after_ms().then(|| self.retry_after_ms())
  }
  pub fn retry_after_ms(&self) -> i64 {
    unsafe {
      // TODO: b/361751487: This .into() and .try_into() is only
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      // perfectly (and do an unchecked conversion for
      // i32->enum types, since even for closed enums we trust
      // upb to only return one of the named values).
      self.inner.ptr().get_i64_at_index(
        12, (0i64).into()
      ).try_into().unwrap()
    }
  }
  pub fn set_retry_after_ms(&mut self, val: i64) {
    unsafe {
      // TODO: b/361751487: This .into() is only here
      // here for the enum<->i32 case, we should avoid it for
      // other primitives where the types naturally match
      //perfectly.
      self.inner.ptr_mut().set_base_field_i64_at_index(
        12, val.into()
      )
    }
  }

  // payload: optional bytes
  pub fn payload(&self) -> ::protobuf::View<'_, ::protobuf::ProtoBytes> {
    let str_view = unsafe {
      self.inner.ptr().get_string_at_index(
        13, (b"").into()
      )
    };
    unsafe { str_view.as_ref() }
  }
  pub fn set_payload(&mut self, val: impl ::protobuf::IntoProxied<::protobuf::ProtoBytes>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_bytes_field(
        ::protobuf::AsMut::as_mut(self).inner,
        13,
        val);
    }
  }

  // tags: repeated message prost.telemetry.Tag
  pub fn tags(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::Tag> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        14
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::Tag>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn tags_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::Tag> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        14,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_tags(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::Tag>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        14,
        src);
    }
  }

  // events: repeated message prost.telemetry.SpanEvent
  pub fn events(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::SpanEvent> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        15
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::SpanEvent>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn events_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::SpanEvent> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        15,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_events(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::SpanEvent>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        15,
        src);
    }
  }

}  // impl TelemetryRecord

impl ::std::ops::Drop for TelemetryRecord {
  #[inline]
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for TelemetryRecord {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for TelemetryRecord {
  type Proxied = Self;
  fn as_view(&self) -> TelemetryRecordView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for TelemetryRecord {
  type MutProxied = Self;
  fn as_mut(&mut self) -> TelemetryRecordMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for TelemetryRecord {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::telemetry_proto::prost__telemetry__TelemetryRecord_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$,P+P+P)P(P.P/P P!P1X1X1T+0PGG");
        ::protobuf::__internal::runtime::link_mini_table(
            super::telemetry_proto::prost__telemetry__TelemetryRecord_msg_init.0, &[<super::telemetry_proto::Tag as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            <super::telemetry_proto::SpanEvent as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::telemetry_proto::prost__telemetry__TelemetryRecord_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for TelemetryRecord {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for TelemetryRecord {
  type Msg = TelemetryRecord;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryRecord> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryRecord {
  type Msg = TelemetryRecord;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryRecord> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for TelemetryRecordMut<'_> {
  type Msg = TelemetryRecord;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryRecord> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryRecordMut<'_> {
  type Msg = TelemetryRecord;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryRecord> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryRecordView<'_> {
  type Msg = TelemetryRecord;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryRecord> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for TelemetryRecordMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



// This variable must not be referenced except by protobuf generated
// code.
pub(crate) static mut prost__telemetry__TelemetryBatch_msg_init: ::protobuf::__internal::runtime::MiniTableInitPtr =
    ::protobuf::__internal::runtime::MiniTableInitPtr(::protobuf::__internal::runtime::MiniTablePtr::dangling());
#[allow(non_camel_case_types)]
pub struct TelemetryBatch {
  inner: ::protobuf::__internal::runtime::OwnedMessageInner<TelemetryBatch>
}

impl ::protobuf::Message for TelemetryBatch {
  type MessageView<'msg> = TelemetryBatchView<'msg>;
  type MessageMut<'msg> = TelemetryBatchMut<'msg>;
}

impl ::std::default::Default for TelemetryBatch {
  fn default() -> Self {
    Self::new()
  }
}

impl ::std::fmt::Debug for TelemetryBatch {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

// SAFETY:
// - `TelemetryBatch` is `Sync` because it does not implement interior mutability.
//    Neither does `TelemetryBatchMut`.
unsafe impl ::std::marker::Sync for TelemetryBatch {}

// SAFETY:
// - `TelemetryBatch` is `Send` because it uniquely owns its arena and does
//   not use thread-local data.
unsafe impl ::std::marker::Send for TelemetryBatch {}

impl ::protobuf::Proxied for TelemetryBatch {
  type View<'msg> = TelemetryBatchView<'msg>;
}

impl ::protobuf::__internal::SealedInternal for TelemetryBatch {}

impl ::protobuf::MutProxied for TelemetryBatch {
  type Mut<'msg> = TelemetryBatchMut<'msg>;
}

#[derive(Copy, Clone)]
#[allow(dead_code)]
pub struct TelemetryBatchView<'msg> {
  inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryBatch>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TelemetryBatchView<'msg> {}

impl<'msg> ::protobuf::MessageView<'msg> for TelemetryBatchView<'msg> {
  type Message = TelemetryBatch;
}

impl ::std::fmt::Debug for TelemetryBatchView<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl ::std::default::Default for TelemetryBatchView<'_> {
  fn default() -> TelemetryBatchView<'static> {
    ::protobuf::__internal::runtime::MessageViewInner::default().into()
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryBatch>> for TelemetryBatchView<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageViewInner<'msg, TelemetryBatch>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TelemetryBatchView<'msg> {

  pub fn to_owned(&self) -> TelemetryBatch {
    ::protobuf::IntoProxied::into_proxied(*self, ::protobuf::__internal::Private)
  }

  // records: repeated message prost.telemetry.TelemetryRecord
  pub fn records(self) -> ::protobuf::RepeatedView<'msg, super::telemetry_proto::TelemetryRecord> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        0
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::TelemetryRecord>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }

}

// SAFETY:
// - `TelemetryBatchView` is `Sync` because it does not support mutation.
unsafe impl ::std::marker::Sync for TelemetryBatchView<'_> {}

// SAFETY:
// - `TelemetryBatchView` is `Send` because while its alive a `TelemetryBatchMut` cannot.
// - `TelemetryBatchView` does not use thread-local data.
unsafe impl ::std::marker::Send for TelemetryBatchView<'_> {}

impl<'msg> ::protobuf::AsView for TelemetryBatchView<'msg> {
  type Proxied = TelemetryBatch;
  fn as_view(&self) -> ::protobuf::View<'msg, TelemetryBatch> {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TelemetryBatchView<'msg> {
  fn into_view<'shorter>(self) -> TelemetryBatchView<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

impl<'msg> ::protobuf::IntoProxied<TelemetryBatch> for TelemetryBatchView<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> TelemetryBatch {
    let mut dst = TelemetryBatch::new();
    assert!(unsafe {
      dst.inner.ptr_mut().deep_copy(self.inner.ptr(), dst.inner.arena())
    });
    dst
  }
}

impl<'msg> ::protobuf::IntoProxied<TelemetryBatch> for TelemetryBatchMut<'msg> {
  fn into_proxied(self, _private: ::protobuf::__internal::Private) -> TelemetryBatch {
    ::protobuf::IntoProxied::into_proxied(::protobuf::IntoView::into_view(self), _private)
  }
}

impl ::protobuf::__internal::EntityType for TelemetryBatch {
    type Tag = ::protobuf::__internal::entity_tag::MessageTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TelemetryBatchView<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::ViewProxyTag;
}

impl<'msg> ::protobuf::__internal::EntityType for TelemetryBatchMut<'msg> {
    type Tag = ::protobuf::__internal::entity_tag::MutProxyTag;
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub struct TelemetryBatchMut<'msg> {
  inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryBatch>,
}

impl<'msg> ::protobuf::__internal::SealedInternal for TelemetryBatchMut<'msg> {}

impl<'msg> ::protobuf::MessageMut<'msg> for TelemetryBatchMut<'msg> {
  type Message = TelemetryBatch;
}

impl ::std::fmt::Debug for TelemetryBatchMut<'_> {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    write!(f, "{}", ::protobuf::__internal::runtime::debug_string(self))
  }
}

impl<'msg> From<::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryBatch>> for TelemetryBatchMut<'msg> {
  fn from(inner: ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryBatch>) -> Self {
    Self { inner }
  }
}

#[allow(dead_code)]
impl<'msg> TelemetryBatchMut<'msg> {

  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private)
    -> ::protobuf::__internal::runtime::MessageMutInner<'msg, TelemetryBatch> {
    self.inner.reborrow()
  }

  pub fn to_owned(&self) -> TelemetryBatch {
    ::protobuf::AsView::as_view(self).to_owned()
  }

  // records: repeated message prost.telemetry.TelemetryRecord
  pub fn records(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::TelemetryRecord> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        0
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::TelemetryRecord>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn records_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::TelemetryRecord> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        0,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_records(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::TelemetryRecord>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        src);
    }
  }

}

// SAFETY:
// - `TelemetryBatchMut` does not perform any shared mutation.
unsafe impl ::std::marker::Send for TelemetryBatchMut<'_> {}

// SAFETY:
// - `TelemetryBatchMut` does not perform any shared mutation.
unsafe impl ::std::marker::Sync for TelemetryBatchMut<'_> {}

impl<'msg> ::protobuf::AsView for TelemetryBatchMut<'msg> {
  type Proxied = TelemetryBatch;
  fn as_view(&self) -> ::protobuf::View<'_, TelemetryBatch> {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for TelemetryBatchMut<'msg> {
  fn into_view<'shorter>(self) -> ::protobuf::View<'shorter, TelemetryBatch>
  where
      'msg: 'shorter {
    self.inner.as_view().into()
  }
}

impl<'msg> ::protobuf::AsMut for TelemetryBatchMut<'msg> {
  type MutProxied = TelemetryBatch;
  fn as_mut(&mut self) -> TelemetryBatchMut<'msg> {
    self.inner.reborrow().into()
  }
}

impl<'msg> ::protobuf::IntoMut<'msg> for TelemetryBatchMut<'msg> {
  fn into_mut<'shorter>(self) -> TelemetryBatchMut<'shorter>
  where
      'msg: 'shorter {
    self
  }
}

#[allow(dead_code)]
impl TelemetryBatch {
  pub fn new() -> Self {
    Self { inner: ::protobuf::__internal::runtime::OwnedMessageInner::<Self>::new() }
  }


  #[doc(hidden)]
  pub fn as_message_mut_inner(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessageMutInner<'_, TelemetryBatch> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner)
  }

  pub fn as_view(&self) -> TelemetryBatchView<'_> {
    ::protobuf::__internal::runtime::MessageViewInner::view_of_owned(&self.inner).into()
  }

  pub fn as_mut(&mut self) -> TelemetryBatchMut<'_> {
    ::protobuf::__internal::runtime::MessageMutInner::mut_of_owned(&mut self.inner).into()
  }

  // records: repeated message prost.telemetry.TelemetryRecord
  pub fn records(&self) -> ::protobuf::RepeatedView<'_, super::telemetry_proto::TelemetryRecord> {
    unsafe {
      self.inner.ptr().get_array_at_index(
        0
      )
    }.map_or_else(
        ::protobuf::__internal::runtime::empty_array::<super::telemetry_proto::TelemetryRecord>,
        |raw| unsafe {
          ::protobuf::RepeatedView::from_raw(::protobuf::__internal::Private, raw)
        }
      )
  }
  pub fn records_mut(&mut self) -> ::protobuf::RepeatedMut<'_, super::telemetry_proto::TelemetryRecord> {
    unsafe {
      let raw_array = self.inner.ptr_mut().get_or_create_mutable_array_at_index(
        0,
        self.inner.arena()
      ).expect("alloc should not fail");
      ::protobuf::RepeatedMut::from_inner(
        ::protobuf::__internal::Private,
        ::protobuf::__internal::runtime::InnerRepeatedMut::new(
          raw_array, self.inner.arena(),
        ),
      )
    }
  }
  pub fn set_records(&mut self, src: impl ::protobuf::IntoProxied<::protobuf::Repeated<super::telemetry_proto::TelemetryRecord>>) {
    unsafe {
      ::protobuf::__internal::runtime::message_set_repeated_field(
        ::protobuf::AsMut::as_mut(self).inner,
        0,
        src);
    }
  }

}  // impl TelemetryBatch

impl ::std::ops::Drop for TelemetryBatch {
  #[inline]
  fn drop(&mut self) {
  }
}

impl ::std::clone::Clone for TelemetryBatch {
  fn clone(&self) -> Self {
    self.as_view().to_owned()
  }
}

impl ::protobuf::AsView for TelemetryBatch {
  type Proxied = Self;
  fn as_view(&self) -> TelemetryBatchView<'_> {
    self.as_view()
  }
}

impl ::protobuf::AsMut for TelemetryBatch {
  type MutProxied = Self;
  fn as_mut(&mut self) -> TelemetryBatchMut<'_> {
    self.as_mut()
  }
}

unsafe impl ::protobuf::__internal::runtime::AssociatedMiniTable for TelemetryBatch {
  fn mini_table() -> ::protobuf::__internal::runtime::MiniTablePtr {
    static ONCE_LOCK: ::std::sync::OnceLock<::protobuf::__internal::runtime::MiniTableInitPtr> =
        ::std::sync::OnceLock::new();
    unsafe {
      ONCE_LOCK.get_or_init(|| {
        super::telemetry_proto::prost__telemetry__TelemetryBatch_msg_init.0 =
            ::protobuf::__internal::runtime::build_mini_table("$G");
        ::protobuf::__internal::runtime::link_mini_table(
            super::telemetry_proto::prost__telemetry__TelemetryBatch_msg_init.0, &[<super::telemetry_proto::TelemetryRecord as ::protobuf::__internal::runtime::AssociatedMiniTable>::mini_table(),
            ], &[]);
        ::protobuf::__internal::runtime::MiniTableInitPtr(super::telemetry_proto::prost__telemetry__TelemetryBatch_msg_init.0)
      }).0
    }
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetArena for TelemetryBatch {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for TelemetryBatch {
  type Msg = TelemetryBatch;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryBatch> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryBatch {
  type Msg = TelemetryBatch;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryBatch> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtrMut for TelemetryBatchMut<'_> {
  type Msg = TelemetryBatch;
  fn get_ptr_mut(&mut self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryBatch> {
    self.inner.ptr_mut()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryBatchMut<'_> {
  type Msg = TelemetryBatch;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryBatch> {
    self.inner.ptr()
  }
}
unsafe impl ::protobuf::__internal::runtime::UpbGetMessagePtr for TelemetryBatchView<'_> {
  type Msg = TelemetryBatch;
  fn get_ptr(&self, _private: ::protobuf::__internal::Private) -> ::protobuf::__internal::runtime::MessagePtr<TelemetryBatch> {
    self.inner.ptr()
  }
}

unsafe impl ::protobuf::__internal::runtime::UpbGetArena for TelemetryBatchMut<'_> {
  fn get_arena(&mut self, _private: ::protobuf::__internal::Private) -> &::protobuf::__internal::runtime::Arena {
    self.inner.arena()
  }
}



#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Severity(i32);

#[allow(non_upper_case_globals)]
impl Severity {
  pub const Trace: Severity = Severity(0);
  pub const Debug: Severity = Severity(1);
  pub const Info: Severity = Severity(2);
  pub const Warn: Severity = Severity(3);
  pub const Error: Severity = Severity(4);
  pub const Fatal: Severity = Severity(5);

  fn constant_name(&self) -> ::std::option::Option<&'static str> {
    #[allow(unreachable_patterns)] // In the case of aliases, just emit them all and let the first one match.
    Some(match self.0 {
      0 => "Trace",
      1 => "Debug",
      2 => "Info",
      3 => "Warn",
      4 => "Error",
      5 => "Fatal",
      _ => return None
    })
  }
}

impl ::std::convert::From<Severity> for i32 {
  fn from(val: Severity) -> i32 {
    val.0
  }
}

impl ::std::convert::From<i32> for Severity {
  fn from(val: i32) -> Severity {
    Self(val)
  }
}

impl ::std::default::Default for Severity {
  fn default() -> Self {
    Self(0)
  }
}

impl ::std::fmt::Debug for Severity {
  fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
    if let Some(constant_name) = self.constant_name() {
      write!(f, "Severity::{}", constant_name)
    } else {
      write!(f, "Severity::from({})", self.0)
    }
  }
}

impl ::protobuf::IntoProxied<i32> for Severity {
  fn into_proxied(self, _: ::protobuf::__internal::Private) -> i32 {
    self.0
  }
}

impl ::protobuf::__internal::SealedInternal for Severity {}

impl ::protobuf::Proxied for Severity {
  type View<'a> = Severity;
}

impl ::protobuf::AsView for Severity {
  type Proxied = Severity;

  fn as_view(&self) -> Severity {
    *self
  }
}

impl<'msg> ::protobuf::IntoView<'msg> for Severity {
  fn into_view<'shorter>(self) -> Severity where 'msg: 'shorter {
    self
  }
}

// SAFETY: this is an enum type
unsafe impl ::protobuf::__internal::Enum for Severity {
  const NAME: &'static str = "Severity";

  fn is_known(value: i32) -> bool {
    matches!(value, 0|1|2|3|4|5)
  }
}

impl ::protobuf::__internal::EntityType for Severity {
    type Tag = ::protobuf::__internal::entity_tag::EnumTag;
}


