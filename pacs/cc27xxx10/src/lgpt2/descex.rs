#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `NCH` reader - Number of channels."]
pub type NchR = crate::FieldReader;
#[doc = "Counter bit-width. The maximum counter value is equal to 2^CNTRW-1.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cntrw {
    #[doc = "2: 32-bit counter."]
    Cntr32 = 2,
    #[doc = "1: 24-bit counter."]
    Cntr24 = 1,
    #[doc = "0: 16-bit counter."]
    Cntr16 = 0,
}
impl From<Cntrw> for u8 {
    #[inline(always)]
    fn from(variant: Cntrw) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cntrw {
    type Ux = u8;
}
impl crate::IsEnum for Cntrw {}
#[doc = "Field `CNTRW` reader - Counter bit-width. The maximum counter value is equal to 2^CNTRW-1."]
pub type CntrwR = crate::FieldReader<Cntrw>;
impl CntrwR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cntrw> {
        match self.bits {
            2 => Some(Cntrw::Cntr32),
            1 => Some(Cntrw::Cntr24),
            0 => Some(Cntrw::Cntr16),
            _ => None,
        }
    }
    #[doc = "32-bit counter."]
    #[inline(always)]
    pub fn is_cntr32(&self) -> bool {
        *self == Cntrw::Cntr32
    }
    #[doc = "24-bit counter."]
    #[inline(always)]
    pub fn is_cntr24(&self) -> bool {
        *self == Cntrw::Cntr24
    }
    #[doc = "16-bit counter."]
    #[inline(always)]
    pub fn is_cntr16(&self) -> bool {
        *self == Cntrw::Cntr16
    }
}
#[doc = "Field `HINT` reader - Has interrupt output and logic."]
pub type HintR = crate::BitReader;
#[doc = "Field `HDMA` reader - Has uDMA output and logic."]
pub type HdmaR = crate::BitReader;
#[doc = "Field `CIFS` reader - Channel input filter size. The prevailing state filter can maximum be configured to 2^CIFS-1."]
pub type CifsR = crate::FieldReader;
#[doc = "Field `HCIF` reader - Has channel input filter."]
pub type HcifR = crate::BitReader;
#[doc = "Field `HQDEC` reader - Has Quadrature Decoder."]
pub type HqdecR = crate::BitReader;
#[doc = "Field `PREW` reader - Prescale width. The prescaler can maximum be configured to 2^PREW-1."]
pub type PrewR = crate::FieldReader;
#[doc = "Field `HDBF` reader - Has Dead-Band, Fault, and Park logic."]
pub type HdbfR = crate::BitReader;
#[doc = "Field `HIR` reader - Has IR logic."]
pub type HirR = crate::BitReader;
impl R {
    #[doc = "Bits 0:3 - Number of channels."]
    #[inline(always)]
    pub fn nch(&self) -> NchR {
        NchR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Counter bit-width. The maximum counter value is equal to 2^CNTRW-1."]
    #[inline(always)]
    pub fn cntrw(&self) -> CntrwR {
        CntrwR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Has interrupt output and logic."]
    #[inline(always)]
    pub fn hint(&self) -> HintR {
        HintR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Has uDMA output and logic."]
    #[inline(always)]
    pub fn hdma(&self) -> HdmaR {
        HdmaR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:11 - Channel input filter size. The prevailing state filter can maximum be configured to 2^CIFS-1."]
    #[inline(always)]
    pub fn cifs(&self) -> CifsR {
        CifsR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - Has channel input filter."]
    #[inline(always)]
    pub fn hcif(&self) -> HcifR {
        HcifR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Has Quadrature Decoder."]
    #[inline(always)]
    pub fn hqdec(&self) -> HqdecR {
        HqdecR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:17 - Prescale width. The prescaler can maximum be configured to 2^PREW-1."]
    #[inline(always)]
    pub fn prew(&self) -> PrewR {
        PrewR::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bit 18 - Has Dead-Band, Fault, and Park logic."]
    #[inline(always)]
    pub fn hdbf(&self) -> HdbfR {
        HdbfR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Has IR logic."]
    #[inline(always)]
    pub fn hir(&self) -> HirR {
        HirR::new(((self.bits >> 19) & 1) != 0)
    }
}
#[doc = "Description Extended This register describes the parameters of the LGPT.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x0002_38c3"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x0002_38c3;
}
