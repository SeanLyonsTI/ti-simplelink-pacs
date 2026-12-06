#[doc = "Register `LFQUALCTL` reader"]
pub type R = crate::R<LfqualctlSpec>;
#[doc = "Register `LFQUALCTL` writer"]
pub type W = crate::W<LfqualctlSpec>;
#[doc = "Field `CONSEC` reader - Number of consecutive times the LFCLK period error has to be smaller than MAXERR to be considered \"good\". Setting this value to 0 will bypass clock qualification, and the \"good\" indicator will always be 1."]
pub type ConsecR = crate::FieldReader;
#[doc = "Field `CONSEC` writer - Number of consecutive times the LFCLK period error has to be smaller than MAXERR to be considered \"good\". Setting this value to 0 will bypass clock qualification, and the \"good\" indicator will always be 1."]
pub type ConsecW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `MAXERR` reader - Maximum LFCLK period error. Value given in microseconds, 3 integer bits + 3 fractional bits."]
pub type MaxerrR = crate::FieldReader;
#[doc = "Field `MAXERR` writer - Maximum LFCLK period error. Value given in microseconds, 3 integer bits + 3 fractional bits."]
pub type MaxerrW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:7 - Number of consecutive times the LFCLK period error has to be smaller than MAXERR to be considered \"good\". Setting this value to 0 will bypass clock qualification, and the \"good\" indicator will always be 1."]
    #[inline(always)]
    pub fn consec(&self) -> ConsecR {
        ConsecR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - Maximum LFCLK period error. Value given in microseconds, 3 integer bits + 3 fractional bits."]
    #[inline(always)]
    pub fn maxerr(&self) -> MaxerrR {
        MaxerrR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Number of consecutive times the LFCLK period error has to be smaller than MAXERR to be considered \"good\". Setting this value to 0 will bypass clock qualification, and the \"good\" indicator will always be 1."]
    #[inline(always)]
    pub fn consec(&mut self) -> ConsecW<'_, LfqualctlSpec> {
        ConsecW::new(self, 0)
    }
    #[doc = "Bits 8:13 - Maximum LFCLK period error. Value given in microseconds, 3 integer bits + 3 fractional bits."]
    #[inline(always)]
    pub fn maxerr(&mut self) -> MaxerrW<'_, LfqualctlSpec> {
        MaxerrW::new(self, 8)
    }
}
#[doc = "Low frequency clock qualification control\n\nYou can [`read`](crate::Reg::read) this register and get [`lfqualctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lfqualctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LfqualctlSpec;
impl crate::RegisterSpec for LfqualctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfqualctl::R`](R) reader structure"]
impl crate::Readable for LfqualctlSpec {}
#[doc = "`write(|w| ..)` method takes [`lfqualctl::W`](W) writer structure"]
impl crate::Writable for LfqualctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LFQUALCTL to value 0x2064"]
impl crate::Resettable for LfqualctlSpec {
    const RESET_VALUE: u32 = 0x2064;
}
