#[doc = "Register `PARDBG` reader"]
pub type R = crate::R<PardbgSpec>;
#[doc = "Register `PARDBG` writer"]
pub type W = crate::W<PardbgSpec>;
#[doc = "Field `ADDR` reader - Debug Parity Error Address Offset.##br##When CFG.PARDBGEN is 1, this field is used to set a parity debug address offset. Writes within this address offset will force incorrect parity bits to be stored together with the data written. The following reads within this same address offset will thus result in parity errors to be generated."]
pub type AddrR = crate::FieldReader<u32>;
#[doc = "Field `ADDR` writer - Debug Parity Error Address Offset.##br##When CFG.PARDBGEN is 1, this field is used to set a parity debug address offset. Writes within this address offset will force incorrect parity bits to be stored together with the data written. The following reads within this same address offset will thus result in parity errors to be generated."]
pub type AddrW<'a, REG> = crate::FieldWriter<'a, REG, 18, u32>;
impl R {
    #[doc = "Bits 2:19 - Debug Parity Error Address Offset.##br##When CFG.PARDBGEN is 1, this field is used to set a parity debug address offset. Writes within this address offset will force incorrect parity bits to be stored together with the data written. The following reads within this same address offset will thus result in parity errors to be generated."]
    #[inline(always)]
    pub fn addr(&self) -> AddrR {
        AddrR::new((self.bits >> 2) & 0x0003_ffff)
    }
}
impl W {
    #[doc = "Bits 2:19 - Debug Parity Error Address Offset.##br##When CFG.PARDBGEN is 1, this field is used to set a parity debug address offset. Writes within this address offset will force incorrect parity bits to be stored together with the data written. The following reads within this same address offset will thus result in parity errors to be generated."]
    #[inline(always)]
    pub fn addr(&mut self) -> AddrW<'_, PardbgSpec> {
        AddrW::new(self, 2)
    }
}
#[doc = "Parity error check debug address setting\n\nYou can [`read`](crate::Reg::read) this register and get [`pardbg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pardbg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PardbgSpec;
impl crate::RegisterSpec for PardbgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pardbg::R`](R) reader structure"]
impl crate::Readable for PardbgSpec {}
#[doc = "`write(|w| ..)` method takes [`pardbg::W`](W) writer structure"]
impl crate::Writable for PardbgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PARDBG to value 0"]
impl crate::Resettable for PardbgSpec {}
