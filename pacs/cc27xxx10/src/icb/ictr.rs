#[doc = "Register `ICTR` reader"]
pub type R = crate::R<IctrSpec>;
#[doc = "Register `ICTR` writer"]
pub type W = crate::W<IctrSpec>;
#[doc = "Field `INTLINESNUM` reader - Indicates the number of the highest implemented register in each of the NVIC control register sets, or in the case of NVIC_IPR*n, 4×INTLINESNUM"]
pub type IntlinesnumR = crate::FieldReader;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:3 - Indicates the number of the highest implemented register in each of the NVIC control register sets, or in the case of NVIC_IPR*n, 4×INTLINESNUM"]
    #[inline(always)]
    pub fn intlinesnum(&self) -> IntlinesnumR {
        IntlinesnumR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits >> 4) & 0x0fff_ffff)
    }
}
impl W {}
#[doc = "Provides information about the interrupt controller\n\nYou can [`read`](crate::Reg::read) this register and get [`ictr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ictr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IctrSpec;
impl crate::RegisterSpec for IctrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ictr::R`](R) reader structure"]
impl crate::Readable for IctrSpec {}
#[doc = "`write(|w| ..)` method takes [`ictr::W`](W) writer structure"]
impl crate::Writable for IctrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICTR to value 0"]
impl crate::Resettable for IctrSpec {}
