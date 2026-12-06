#[doc = "Register `WEPRA` reader"]
pub type R = crate::R<WepraSpec>;
#[doc = "Register `WEPRA` writer"]
pub type W = crate::W<WepraSpec>;
#[doc = "Field `VAL` reader - Flash write/erase protection configuration value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Flash write/erase protection configuration value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Flash write/erase protection configuration value."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, WepraSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Write Erase Protect Main A. This register allows the first 32 sectors of the logical bank 0 main region to be protected from program or erase, with 1 bit protecting each sector (sector 0 to sector 31). This register is sticky 0\n\nYou can [`read`](crate::Reg::read) this register and get [`wepra::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wepra::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WepraSpec;
impl crate::RegisterSpec for WepraSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wepra::R`](R) reader structure"]
impl crate::Readable for WepraSpec {}
#[doc = "`write(|w| ..)` method takes [`wepra::W`](W) writer structure"]
impl crate::Writable for WepraSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRA to value 0xffff_ffff"]
impl crate::Resettable for WepraSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
