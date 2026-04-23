#[doc = "Register `DEMSWQU1` reader"]
pub type R = crate::R<Demswqu1Spec>;
#[doc = "Register `DEMSWQU1` writer"]
pub type W = crate::W<Demswqu1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Synced {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Synced> for bool {
    #[inline(always)]
    fn from(variant: Synced) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYNCED` reader - Internal. Only to be used through TI provided API."]
pub type SyncedR = crate::BitReader<Synced>;
impl SyncedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Synced {
        match self.bits {
            true => Synced::One,
            false => Synced::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Synced::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Synced::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    B = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    A = 0,
}
impl From<Swsel> for bool {
    #[inline(always)]
    fn from(variant: Swsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWSEL` reader - Internal. Only to be used through TI provided API."]
pub type SwselR = crate::BitReader<Swsel>;
impl SwselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swsel {
        match self.bits {
            true => Swsel::B,
            false => Swsel::A,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_b(&self) -> bool {
        *self == Swsel::B
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_a(&self) -> bool {
        *self == Swsel::A
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mafccompval {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Mafccompval> for u8 {
    #[inline(always)]
    fn from(variant: Mafccompval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mafccompval {
    type Ux = u8;
}
impl crate::IsEnum for Mafccompval {}
#[doc = "Field `MAFCCOMPVAL` reader - Internal. Only to be used through TI provided API."]
pub type MafccompvalR = crate::FieldReader<Mafccompval>;
impl MafccompvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mafccompval> {
        match self.bits {
            255 => Some(Mafccompval::Allones),
            0 => Some(Mafccompval::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Mafccompval::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Mafccompval::Allzeros
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn synced(&self) -> SyncedR {
        SyncedR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn swsel(&self) -> SwselR {
        SwselR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mafccompval(&self) -> MafccompvalR {
        MafccompvalR::new(((self.bits >> 2) & 0xff) as u8)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demswqu1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demswqu1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demswqu1Spec;
impl crate::RegisterSpec for Demswqu1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demswqu1::R`](R) reader structure"]
impl crate::Readable for Demswqu1Spec {}
#[doc = "`write(|w| ..)` method takes [`demswqu1::W`](W) writer structure"]
impl crate::Writable for Demswqu1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMSWQU1 to value 0"]
impl crate::Resettable for Demswqu1Spec {
    const RESET_VALUE: u32 = 0;
}
