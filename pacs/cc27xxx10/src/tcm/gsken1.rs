#[doc = "Register `GSKEN1` reader"]
pub type R = crate::R<Gsken1Spec>;
#[doc = "Register `GSKEN1` writer"]
pub type W = crate::W<Gsken1Spec>;
#[doc = "Field `EN` reader - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= LGPT target gasket enable \\[1\\]
= NOWRAPPER target gasket enable \\[2\\]
= VIMS target gasket enable \\[3\\]
= HSM target gasket enable \\[4\\]
= PMC target gasket enable \\[5\\]
= CKMDIG target gasket enable \\[6\\]
= RTC target gasket enable \\[7\\]
= IOC target gasket enable \\[8\\]
= SYS0 target gasket enable \\[9\\]
= EVTULL target gasket enable \\[10\\]
= PMUDIG target gasket enable \\[11\\]
= DEBUGSS target gasket enable \\[12\\]
= HSM mailbox 1 target gasket enable \\[13\\]
= HSM mailbox 2 target gasket enable \\[14\\]
= HSM mailbox 3 target gasket enable \\[15\\]
= HSM mailbox 4 target gasket enable \\[16\\]
= HSM config target gasket enable"]
pub type EnR = crate::FieldReader<u32>;
#[doc = "Field `EN` writer - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= LGPT target gasket enable \\[1\\]
= NOWRAPPER target gasket enable \\[2\\]
= VIMS target gasket enable \\[3\\]
= HSM target gasket enable \\[4\\]
= PMC target gasket enable \\[5\\]
= CKMDIG target gasket enable \\[6\\]
= RTC target gasket enable \\[7\\]
= IOC target gasket enable \\[8\\]
= SYS0 target gasket enable \\[9\\]
= EVTULL target gasket enable \\[10\\]
= PMUDIG target gasket enable \\[11\\]
= DEBUGSS target gasket enable \\[12\\]
= HSM mailbox 1 target gasket enable \\[13\\]
= HSM mailbox 2 target gasket enable \\[14\\]
= HSM mailbox 3 target gasket enable \\[15\\]
= HSM mailbox 4 target gasket enable \\[16\\]
= HSM config target gasket enable"]
pub type EnW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `PAR` reader - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN1\\[23:16\\])"]
pub type ParR = crate::FieldReader;
#[doc = "Field `PAR` writer - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN1\\[23:16\\])"]
pub type ParW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:16 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= LGPT target gasket enable \\[1\\]
= NOWRAPPER target gasket enable \\[2\\]
= VIMS target gasket enable \\[3\\]
= HSM target gasket enable \\[4\\]
= PMC target gasket enable \\[5\\]
= CKMDIG target gasket enable \\[6\\]
= RTC target gasket enable \\[7\\]
= IOC target gasket enable \\[8\\]
= SYS0 target gasket enable \\[9\\]
= EVTULL target gasket enable \\[10\\]
= PMUDIG target gasket enable \\[11\\]
= DEBUGSS target gasket enable \\[12\\]
= HSM mailbox 1 target gasket enable \\[13\\]
= HSM mailbox 2 target gasket enable \\[14\\]
= HSM mailbox 3 target gasket enable \\[15\\]
= HSM mailbox 4 target gasket enable \\[16\\]
= HSM config target gasket enable"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(self.bits & 0x0001_ffff)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN1\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:16 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\]
= LGPT target gasket enable \\[1\\]
= NOWRAPPER target gasket enable \\[2\\]
= VIMS target gasket enable \\[3\\]
= HSM target gasket enable \\[4\\]
= PMC target gasket enable \\[5\\]
= CKMDIG target gasket enable \\[6\\]
= RTC target gasket enable \\[7\\]
= IOC target gasket enable \\[8\\]
= SYS0 target gasket enable \\[9\\]
= EVTULL target gasket enable \\[10\\]
= PMUDIG target gasket enable \\[11\\]
= DEBUGSS target gasket enable \\[12\\]
= HSM mailbox 1 target gasket enable \\[13\\]
= HSM mailbox 2 target gasket enable \\[14\\]
= HSM mailbox 3 target gasket enable \\[15\\]
= HSM mailbox 4 target gasket enable \\[16\\]
= HSM config target gasket enable"]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<Gsken1Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\]
= ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\]
= ~XOR(GSKEN1\\[23:16\\])"]
    #[inline(always)]
    #[must_use]
    pub fn par(&mut self) -> ParW<Gsken1Spec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`gsken1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`gsken1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gsken1Spec;
impl crate::RegisterSpec for Gsken1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gsken1::R`](R) reader structure"]
impl crate::Readable for Gsken1Spec {}
#[doc = "`write(|w| ..)` method takes [`gsken1::W`](W) writer structure"]
impl crate::Writable for Gsken1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets GSKEN1 to value 0x6001_ffff"]
impl crate::Resettable for Gsken1Spec {
    const RESET_VALUE: u32 = 0x6001_ffff;
}
