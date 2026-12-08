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
    pub fn timeout(&mut self) -> TimeoutW<'_, VrefcfgSpec> {
        TimeoutW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`vrefcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vrefcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VrefcfgSpec;
impl crate::RegisterSpec for VrefcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vrefcfg::R`](R) reader structure"]
impl crate::Readable for VrefcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`vrefcfg::W`](W) writer structure"]
impl crate::Writable for VrefcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets VREFCFG to value 0x11"]
impl crate::Resettable for VrefcfgSpec {
    const RESET_VALUE: u32 = 0x11;
}
