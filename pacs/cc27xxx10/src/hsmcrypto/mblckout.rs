#[doc = "Register `MBLCKOUT` reader"]
pub type R = crate::R<MblckoutSpec>;
#[doc = "Register `MBLCKOUT` writer"]
pub type W = crate::W<MblckoutSpec>;
#[doc = "Field `MB1LKOUT` reader - Bit map indicates which Hosts are blocked from accessing mailbox 1"]
pub type Mb1lkoutR = crate::FieldReader;
#[doc = "Field `MB1LKOUT` writer - Bit map indicates which Hosts are blocked from accessing mailbox 1"]
pub type Mb1lkoutW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `MB2LKOUT` reader - Bit map indicates which Hosts are blocked from accessing mailbox 2"]
pub type Mb2lkoutR = crate::FieldReader;
#[doc = "Field `MB2LKOUT` writer - Bit map indicates which Hosts are blocked from accessing mailbox 2"]
pub type Mb2lkoutW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Bit map indicates which Hosts are blocked from accessing mailbox 1"]
    #[inline(always)]
    pub fn mb1lkout(&self) -> Mb1lkoutR {
        Mb1lkoutR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Bit map indicates which Hosts are blocked from accessing mailbox 2"]
    #[inline(always)]
    pub fn mb2lkout(&self) -> Mb2lkoutR {
        Mb2lkoutR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Bit map indicates which Hosts are blocked from accessing mailbox 1"]
    #[inline(always)]
    #[must_use]
    pub fn mb1lkout(&mut self) -> Mb1lkoutW<MblckoutSpec> {
        Mb1lkoutW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Bit map indicates which Hosts are blocked from accessing mailbox 2"]
    #[inline(always)]
    #[must_use]
    pub fn mb2lkout(&mut self) -> Mb2lkoutW<MblckoutSpec> {
        Mb2lkoutW::new(self, 8)
    }
}
#[doc = "Host or Mailbox lockout control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mblckout::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mblckout::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MblckoutSpec;
impl crate::RegisterSpec for MblckoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mblckout::R`](R) reader structure"]
impl crate::Readable for MblckoutSpec {}
#[doc = "`write(|w| ..)` method takes [`mblckout::W`](W) writer structure"]
impl crate::Writable for MblckoutSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MBLCKOUT to value 0x0202"]
impl crate::Resettable for MblckoutSpec {
    const RESET_VALUE: u32 = 0x0202;
}
