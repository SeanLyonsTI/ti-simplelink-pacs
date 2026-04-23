#[doc = "Register `REGWEN` reader"]
pub type R = crate::R<RegwenSpec>;
#[doc = "Register `REGWEN` writer"]
pub type W = crate::W<RegwenSpec>;
#[doc = "Write enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wen {
    #[doc = "1: Disable writes"]
    Dis = 1,
    #[doc = "0: Enable writes"]
    En = 0,
}
impl From<Wen> for bool {
    #[inline(always)]
    fn from(variant: Wen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WEN` reader - Write enable"]
pub type WenR = crate::BitReader<Wen>;
impl WenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wen {
        match self.bits {
            true => Wen::Dis,
            false => Wen::En,
        }
    }
    #[doc = "Disable writes"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Wen::Dis
    }
    #[doc = "Enable writes"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Wen::En
    }
}
#[doc = "Field `WEN` writer - Write enable"]
pub type WenW<'a, REG> = crate::BitWriter<'a, REG, Wen>;
impl<'a, REG> WenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable writes"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Wen::Dis)
    }
    #[doc = "Enable writes"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Wen::En)
    }
}
#[doc = "Program this bit to 0 before writing to WMCFG or any of the gasket enable MMR i.e. GSKEN0, GSKEN1 etc. Once the MMR writes are done, program this bit to 1 again. Then WEN can be programmed 1 to lock the configuration. Note: Do not toggle SYNC and WEN in the same cycle\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sync {
    #[doc = "1: Reset"]
    Rst = 1,
    #[doc = "0: Set"]
    Set = 0,
}
impl From<Sync> for bool {
    #[inline(always)]
    fn from(variant: Sync) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYNC` reader - Program this bit to 0 before writing to WMCFG or any of the gasket enable MMR i.e. GSKEN0, GSKEN1 etc. Once the MMR writes are done, program this bit to 1 again. Then WEN can be programmed 1 to lock the configuration. Note: Do not toggle SYNC and WEN in the same cycle"]
pub type SyncR = crate::BitReader<Sync>;
impl SyncR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sync {
        match self.bits {
            true => Sync::Rst,
            false => Sync::Set,
        }
    }
    #[doc = "Reset"]
    #[inline(always)]
    pub fn is_rst(&self) -> bool {
        *self == Sync::Rst
    }
    #[doc = "Set"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Sync::Set
    }
}
#[doc = "Field `SYNC` writer - Program this bit to 0 before writing to WMCFG or any of the gasket enable MMR i.e. GSKEN0, GSKEN1 etc. Once the MMR writes are done, program this bit to 1 again. Then WEN can be programmed 1 to lock the configuration. Note: Do not toggle SYNC and WEN in the same cycle"]
pub type SyncW<'a, REG> = crate::BitWriter<'a, REG, Sync>;
impl<'a, REG> SyncW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Reset"]
    #[inline(always)]
    pub fn rst(self) -> &'a mut crate::W<REG> {
        self.variant(Sync::Rst)
    }
    #[doc = "Set"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Sync::Set)
    }
}
#[doc = "Field `PAR` reader - Parity bit. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. PAR\\[29\\]
= ~WEN PAR\\[30\\]
= ~SYNC"]
pub type ParR = crate::FieldReader;
#[doc = "Field `PAR` writer - Parity bit. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. PAR\\[29\\]
= ~WEN PAR\\[30\\]
= ~SYNC"]
pub type ParW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - Write enable"]
    #[inline(always)]
    pub fn wen(&self) -> WenR {
        WenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - Program this bit to 0 before writing to WMCFG or any of the gasket enable MMR i.e. GSKEN0, GSKEN1 etc. Once the MMR writes are done, program this bit to 1 again. Then WEN can be programmed 1 to lock the configuration. Note: Do not toggle SYNC and WEN in the same cycle"]
    #[inline(always)]
    pub fn sync(&self) -> SyncR {
        SyncR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Parity bit. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. PAR\\[29\\]
= ~WEN PAR\\[30\\]
= ~SYNC"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Write enable"]
    #[inline(always)]
    #[must_use]
    pub fn wen(&mut self) -> WenW<RegwenSpec> {
        WenW::new(self, 0)
    }
    #[doc = "Bit 8 - Program this bit to 0 before writing to WMCFG or any of the gasket enable MMR i.e. GSKEN0, GSKEN1 etc. Once the MMR writes are done, program this bit to 1 again. Then WEN can be programmed 1 to lock the configuration. Note: Do not toggle SYNC and WEN in the same cycle"]
    #[inline(always)]
    #[must_use]
    pub fn sync(&mut self) -> SyncW<RegwenSpec> {
        SyncW::new(self, 8)
    }
    #[doc = "Bits 29:30 - Parity bit. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. PAR\\[29\\]
= ~WEN PAR\\[30\\]
= ~SYNC"]
    #[inline(always)]
    #[must_use]
    pub fn par(&mut self) -> ParW<RegwenSpec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register blocks writes to all the MMR of TCM once set. This register is protected by odd parity bit. It is sticky 1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`regwen::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`regwen::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegwenSpec;
impl crate::RegisterSpec for RegwenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`regwen::R`](R) reader structure"]
impl crate::Readable for RegwenSpec {}
#[doc = "`write(|w| ..)` method takes [`regwen::W`](W) writer structure"]
impl crate::Writable for RegwenSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets REGWEN to value 0x2000_0100"]
impl crate::Resettable for RegwenSpec {
    const RESET_VALUE: u32 = 0x2000_0100;
}
