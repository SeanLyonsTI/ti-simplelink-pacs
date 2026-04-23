#[doc = "Register `AMPADCSTAT` reader"]
pub type R = crate::R<AmpadcstatSpec>;
#[doc = "Field `BIAS` reader - Internal. Only to be used through TI provided API."]
pub type BiasR = crate::FieldReader;
#[doc = "Field `PEAK` reader - Internal. Only to be used through TI provided API."]
pub type PeakR = crate::FieldReader;
#[doc = "Field `PEAKRAW` reader - Internal. Only to be used through TI provided API."]
pub type PeakrawR = crate::FieldReader;
#[doc = "Field `COMPOUT` reader - Internal. Only to be used through TI provided API."]
pub type CompoutR = crate::BitReader;
impl R {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(&self) -> BiasR {
        BiasR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peak(&self) -> PeakR {
        PeakR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn peakraw(&self) -> PeakrawR {
        PeakrawR::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compout(&self) -> CompoutR {
        CompoutR::new(((self.bits >> 24) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ampadcstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AmpadcstatSpec;
impl crate::RegisterSpec for AmpadcstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ampadcstat::R`](R) reader structure"]
impl crate::Readable for AmpadcstatSpec {}
#[doc = "`reset()` method sets AMPADCSTAT to value 0"]
impl crate::Resettable for AmpadcstatSpec {
    const RESET_VALUE: u32 = 0;
}
