#[doc = "Register `TRCCMD_TRCSTAT` reader"]
pub type R = crate::R<TrccmdTrcstatSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSY` reader - Internal. Only to be used through TI provided API."]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::One,
            false => Busy::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Busy::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Busy::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pkthdr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pkthdr> for u8 {
    #[inline(always)]
    fn from(variant: Pkthdr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pkthdr {
    type Ux = u8;
}
impl crate::IsEnum for Pkthdr {}
#[doc = "Field `PKTHDR` reader - Internal. Only to be used through TI provided API."]
pub type PkthdrR = crate::FieldReader<Pkthdr>;
impl PkthdrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pkthdr> {
        match self.bits {
            255 => Some(Pkthdr::Allones),
            0 => Some(Pkthdr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pkthdr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pkthdr::Allzeros
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Parcnt {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Parcnt> for u8 {
    #[inline(always)]
    fn from(variant: Parcnt) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Parcnt {
    type Ux = u8;
}
impl crate::IsEnum for Parcnt {}
#[doc = "Field `PARCNT` reader - Internal. Only to be used through TI provided API."]
pub type ParcntR = crate::FieldReader<Parcnt>;
impl ParcntR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Parcnt> {
        match self.bits {
            3 => Some(Parcnt::Allones),
            0 => Some(Parcnt::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Parcnt::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Parcnt::Allzeros
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pkthdr(&self) -> PkthdrR {
        PkthdrR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn parcnt(&self) -> ParcntR {
        ParcntR::new(((self.bits >> 24) & 3) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`trccmd_trcstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TrccmdTrcstatSpec;
impl crate::RegisterSpec for TrccmdTrcstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`trccmd_trcstat::R`](R) reader structure"]
impl crate::Readable for TrccmdTrcstatSpec {}
#[doc = "`reset()` method sets TRCCMD_TRCSTAT to value 0"]
impl crate::Resettable for TrccmdTrcstatSpec {
    const RESET_VALUE: u32 = 0;
}
