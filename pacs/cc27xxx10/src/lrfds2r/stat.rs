#[doc = "Register `STAT` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Running> for bool {
    #[inline(always)]
    fn from(variant: Running) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RUNNING` reader - Internal. Only to be used through TI provided API."]
pub type RunningR = crate::BitReader<Running>;
impl RunningR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Running {
        match self.bits {
            true => Running::True,
            false => Running::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Running::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Running::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 4095"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Addrcnt {
    #[doc = "4095: Internal. Only to be used through TI provided API."]
    Allones = 4095,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Addrcnt> for u16 {
    #[inline(always)]
    fn from(variant: Addrcnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Addrcnt {
    type Ux = u16;
}
impl crate::IsEnum for Addrcnt {}
#[doc = "Field `ADDRCNT` reader - Internal. Only to be used through TI provided API."]
pub type AddrcntR = crate::FieldReader<Addrcnt>;
impl AddrcntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Addrcnt> {
        match self.bits {
            4095 => Some(Addrcnt::Allones),
            0 => Some(Addrcnt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Addrcnt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Addrcnt::Allzeros
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn running(&self) -> RunningR {
        RunningR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 16:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn addrcnt(&self) -> AddrcntR {
        AddrcntR::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`reset()` method sets STAT to value 0x0fff_0000"]
impl crate::Resettable for StatSpec {
    const RESET_VALUE: u32 = 0x0fff_0000;
}
