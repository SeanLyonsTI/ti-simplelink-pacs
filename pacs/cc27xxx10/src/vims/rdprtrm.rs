#[doc = "Register `RDPRTRM` reader"]
pub type R = crate::R<RdprtrmSpec>;
#[doc = "Register `RDPRTRM` writer"]
pub type W = crate::W<RdprtrmSpec>;
#[doc = "Field `FCFG` reader - FCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This register is sticky 0"]
pub type FcfgR = crate::FieldReader;
#[doc = "Field `FCFG` writer - FCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This register is sticky 0"]
pub type FcfgW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `SCFG` reader - SCFG read protection configuration. This field is sticky 0"]
pub type ScfgR = crate::BitReader;
#[doc = "Field `SCFG` writer - SCFG read protection configuration. This field is sticky 0"]
pub type ScfgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:5 - FCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This register is sticky 0"]
    #[inline(always)]
    pub fn fcfg(&self) -> FcfgR {
        FcfgR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - SCFG read protection configuration. This field is sticky 0"]
    #[inline(always)]
    pub fn scfg(&self) -> ScfgR {
        ScfgR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - FCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This register is sticky 0"]
    #[inline(always)]
    #[must_use]
    pub fn fcfg(&mut self) -> FcfgW<RdprtrmSpec> {
        FcfgW::new(self, 0)
    }
    #[doc = "Bit 7 - SCFG read protection configuration. This field is sticky 0"]
    #[inline(always)]
    #[must_use]
    pub fn scfg(&mut self) -> ScfgW<RdprtrmSpec> {
        ScfgW::new(self, 7)
    }
}
#[doc = "Read Protect Trim\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprtrm::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprtrm::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdprtrmSpec;
impl crate::RegisterSpec for RdprtrmSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rdprtrm::R`](R) reader structure"]
impl crate::Readable for RdprtrmSpec {}
#[doc = "`write(|w| ..)` method takes [`rdprtrm::W`](W) writer structure"]
impl crate::Writable for RdprtrmSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RDPRTRM to value 0xbf"]
impl crate::Resettable for RdprtrmSpec {
    const RESET_VALUE: u32 = 0xbf;
}
