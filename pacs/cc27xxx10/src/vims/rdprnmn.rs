#[doc = "Register `RDPRNMN` reader"]
pub type R = crate::R<RdprnmnSpec>;
#[doc = "Register `RDPRNMN` writer"]
pub type W = crate::W<RdprnmnSpec>;
#[doc = "Field `CCFG` reader - CCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This field is sticky 0"]
pub type CcfgR = crate::FieldReader;
#[doc = "Field `CCFG` writer - CCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This field is sticky 0"]
pub type CcfgW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `VLOG` reader - VLOG read protection configuration. This field is sticky 0"]
pub type VlogR = crate::BitReader;
#[doc = "Field `VLOG` writer - VLOG read protection configuration. This field is sticky 0"]
pub type VlogW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:5 - CCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This field is sticky 0"]
    #[inline(always)]
    pub fn ccfg(&self) -> CcfgR {
        CcfgR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - VLOG read protection configuration. This field is sticky 0"]
    #[inline(always)]
    pub fn vlog(&self) -> VlogR {
        VlogR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - CCFG read protection configuration. Last 512 bytes of CCFG can be protected with granularity of 16Bytes. This field is sticky 0"]
    #[inline(always)]
    #[must_use]
    pub fn ccfg(&mut self) -> CcfgW<RdprnmnSpec> {
        CcfgW::new(self, 0)
    }
    #[doc = "Bit 7 - VLOG read protection configuration. This field is sticky 0"]
    #[inline(always)]
    #[must_use]
    pub fn vlog(&mut self) -> VlogW<RdprnmnSpec> {
        VlogW::new(self, 7)
    }
}
#[doc = "Read Protect Non-Main regions.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rdprnmn::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rdprnmn::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdprnmnSpec;
impl crate::RegisterSpec for RdprnmnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rdprnmn::R`](R) reader structure"]
impl crate::Readable for RdprnmnSpec {}
#[doc = "`write(|w| ..)` method takes [`rdprnmn::W`](W) writer structure"]
impl crate::Writable for RdprnmnSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RDPRNMN to value 0xbf"]
impl crate::Resettable for RdprnmnSpec {
    const RESET_VALUE: u32 = 0xbf;
}
