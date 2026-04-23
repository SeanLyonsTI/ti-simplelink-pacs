#[doc = "Register `VREFCFG` reader"]
pub type R = crate::R<VrefcfgSpec>;
#[doc = "Register `VREFCFG` writer"]
pub type W = crate::W<VrefcfgSpec>;
#[doc = "Field `TIMEOUT` reader - Internal. Only to be used through TI provided API."]
pub type TimeoutR = crate::FieldReader;
#[doc = "Field `TIMEOUT` writer - Internal. Only to be used through TI provided API."]
pub type TimeoutW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timeout(&self) -> TimeoutR {
        TimeoutR::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timeout(&mut self) -> TimeoutW<VrefcfgSpec> {
        TimeoutW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vrefcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vrefcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VrefcfgSpec;
impl crate::RegisterSpec for VrefcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vrefcfg::R`](R) reader structure"]
impl crate::Readable for VrefcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`vrefcfg::W`](W) writer structure"]
impl crate::Writable for VrefcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VREFCFG to value 0x11"]
impl crate::Resettable for VrefcfgSpec {
    const RESET_VALUE: u32 = 0x11;
}
