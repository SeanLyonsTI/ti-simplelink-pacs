#[doc = "Register `MSGBOX_CMDPAR1` reader"]
pub type R = crate::R<MsgboxCmdpar1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cmdpar1Val {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cmdpar1Val> for u16 {
    #[inline(always)]
    fn from(variant: Cmdpar1Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cmdpar1Val {
    type Ux = u16;
}
impl crate::IsEnum for Cmdpar1Val {}
#[doc = "Field `CMDPAR1_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Cmdpar1ValR = crate::FieldReader<Cmdpar1Val>;
impl Cmdpar1ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cmdpar1Val> {
        match self.bits {
            65535 => Some(Cmdpar1Val::Allones),
            0 => Some(Cmdpar1Val::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cmdpar1Val::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cmdpar1Val::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MsgboxVal {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<MsgboxVal> for u8 {
    #[inline(always)]
    fn from(variant: MsgboxVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MsgboxVal {
    type Ux = u8;
}
impl crate::IsEnum for MsgboxVal {}
#[doc = "Field `MSGBOX_VAL` reader - Internal. Only to be used through TI provided API."]
pub type MsgboxValR = crate::FieldReader<MsgboxVal>;
impl MsgboxValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MsgboxVal> {
        match self.bits {
            255 => Some(MsgboxVal::Allones),
            0 => Some(MsgboxVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == MsgboxVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == MsgboxVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cmdpar1_val(&self) -> Cmdpar1ValR {
        Cmdpar1ValR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn msgbox_val(&self) -> MsgboxValR {
        MsgboxValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`msgbox_cmdpar1::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MsgboxCmdpar1Spec;
impl crate::RegisterSpec for MsgboxCmdpar1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`msgbox_cmdpar1::R`](R) reader structure"]
impl crate::Readable for MsgboxCmdpar1Spec {}
#[doc = "`reset()` method sets MSGBOX_CMDPAR1 to value 0"]
impl crate::Resettable for MsgboxCmdpar1Spec {
    const RESET_VALUE: u32 = 0;
}
