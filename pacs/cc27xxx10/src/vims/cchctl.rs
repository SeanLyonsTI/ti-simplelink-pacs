#[doc = "Register `CCHCTL` reader"]
pub type R = crate::R<CchctlSpec>;
#[doc = "Register `CCHCTL` writer"]
pub type W = crate::W<CchctlSpec>;
#[doc = "Cache Enable. This bit is used to enable the cache. Disabling the cache will flush it\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cchen {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Cchen> for bool {
    #[inline(always)]
    fn from(variant: Cchen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CCHEN` reader - Cache Enable. This bit is used to enable the cache. Disabling the cache will flush it"]
pub type CchenR = crate::BitReader<Cchen>;
impl CchenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cchen {
        match self.bits {
            true => Cchen::En,
            false => Cchen::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cchen::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cchen::Dis
    }
}
#[doc = "Field `CCHEN` writer - Cache Enable. This bit is used to enable the cache. Disabling the cache will flush it"]
pub type CchenW<'a, REG> = crate::BitWriter<'a, REG, Cchen>;
impl<'a, REG> CchenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cchen::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cchen::Dis)
    }
}
#[doc = "Cache Flush. This bit is used to flush the cache on code bus Interface. This bit is self clearing. Writing 0 to this bit has no affect\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cchflush {
    #[doc = "1: Trigger Flush"]
    Trg = 1,
}
impl From<Cchflush> for bool {
    #[inline(always)]
    fn from(variant: Cchflush) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CCHFLUSH` writer - Cache Flush. This bit is used to flush the cache on code bus Interface. This bit is self clearing. Writing 0 to this bit has no affect"]
pub type CchflushW<'a, REG> = crate::BitWriter<'a, REG, Cchflush>;
impl<'a, REG> CchflushW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger Flush"]
    #[inline(always)]
    pub fn trg(self) -> &'a mut crate::W<REG> {
        self.variant(Cchflush::Trg)
    }
}
#[doc = "Line Buffer Enable. This bit is used to enable the Line buffer on system bus Interface. Disabling the Line buffer will flush it\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linen {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Linen> for bool {
    #[inline(always)]
    fn from(variant: Linen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LINEN` reader - Line Buffer Enable. This bit is used to enable the Line buffer on system bus Interface. Disabling the Line buffer will flush it"]
pub type LinenR = crate::BitReader<Linen>;
impl LinenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Linen {
        match self.bits {
            true => Linen::En,
            false => Linen::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Linen::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Linen::Dis
    }
}
#[doc = "Field `LINEN` writer - Line Buffer Enable. This bit is used to enable the Line buffer on system bus Interface. Disabling the Line buffer will flush it"]
pub type LinenW<'a, REG> = crate::BitWriter<'a, REG, Linen>;
impl<'a, REG> LinenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Linen::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Linen::Dis)
    }
}
#[doc = "Line Buffer Flush. This bit is used to flush the Line buffer on system bus Interface. This bit is self clearing. Writing 0 to this bit has no affect\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linflush {
    #[doc = "1: Trigger Flush"]
    Trg = 1,
}
impl From<Linflush> for bool {
    #[inline(always)]
    fn from(variant: Linflush) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LINFLUSH` writer - Line Buffer Flush. This bit is used to flush the Line buffer on system bus Interface. This bit is self clearing. Writing 0 to this bit has no affect"]
pub type LinflushW<'a, REG> = crate::BitWriter<'a, REG, Linflush>;
impl<'a, REG> LinflushW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger Flush"]
    #[inline(always)]
    pub fn trg(self) -> &'a mut crate::W<REG> {
        self.variant(Linflush::Trg)
    }
}
#[doc = "Replacement policy for Cache.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rpolicy {
    #[doc = "1: Sequencial Replacement Policy"]
    Seq = 1,
    #[doc = "0: Random Replacement Policy"]
    Rnd = 0,
}
impl From<Rpolicy> for bool {
    #[inline(always)]
    fn from(variant: Rpolicy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RPOLICY` reader - Replacement policy for Cache."]
pub type RpolicyR = crate::BitReader<Rpolicy>;
impl RpolicyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rpolicy {
        match self.bits {
            true => Rpolicy::Seq,
            false => Rpolicy::Rnd,
        }
    }
    #[doc = "Sequencial Replacement Policy"]
    #[inline(always)]
    pub fn is_seq(&self) -> bool {
        *self == Rpolicy::Seq
    }
    #[doc = "Random Replacement Policy"]
    #[inline(always)]
    pub fn is_rnd(&self) -> bool {
        *self == Rpolicy::Rnd
    }
}
#[doc = "Field `RPOLICY` writer - Replacement policy for Cache."]
pub type RpolicyW<'a, REG> = crate::BitWriter<'a, REG, Rpolicy>;
impl<'a, REG> RpolicyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Sequencial Replacement Policy"]
    #[inline(always)]
    pub fn seq(self) -> &'a mut crate::W<REG> {
        self.variant(Rpolicy::Seq)
    }
    #[doc = "Random Replacement Policy"]
    #[inline(always)]
    pub fn rnd(self) -> &'a mut crate::W<REG> {
        self.variant(Rpolicy::Rnd)
    }
}
#[doc = "Cache Hit/Miss Count Enable.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cnten {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Cnten> for bool {
    #[inline(always)]
    fn from(variant: Cnten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTEN` reader - Cache Hit/Miss Count Enable."]
pub type CntenR = crate::BitReader<Cnten>;
impl CntenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cnten {
        match self.bits {
            true => Cnten::En,
            false => Cnten::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cnten::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cnten::Dis
    }
}
#[doc = "Field `CNTEN` writer - Cache Hit/Miss Count Enable."]
pub type CntenW<'a, REG> = crate::BitWriter<'a, REG, Cnten>;
impl<'a, REG> CntenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cnten::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cnten::Dis)
    }
}
#[doc = "Cache Hit/Miss Count Clear. Writing 0 to this bit has no affect\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cntclr {
    #[doc = "1: Clear Hit/Miss Counter"]
    Clr = 1,
}
impl From<Cntclr> for bool {
    #[inline(always)]
    fn from(variant: Cntclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTCLR` writer - Cache Hit/Miss Count Clear. Writing 0 to this bit has no affect"]
pub type CntclrW<'a, REG> = crate::BitWriter<'a, REG, Cntclr>;
impl<'a, REG> CntclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear Hit/Miss Counter"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Cntclr::Clr)
    }
}
#[doc = "Cache Flush for HSM Cache. This bit is used to flush the cache on HSM bus Interface. This bit is self clearing\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hchflush {
    #[doc = "1: Trigger Flush"]
    Trg = 1,
}
impl From<Hchflush> for bool {
    #[inline(always)]
    fn from(variant: Hchflush) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HCHFLUSH` writer - Cache Flush for HSM Cache. This bit is used to flush the cache on HSM bus Interface. This bit is self clearing"]
pub type HchflushW<'a, REG> = crate::BitWriter<'a, REG, Hchflush>;
impl<'a, REG> HchflushW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger Flush"]
    #[inline(always)]
    pub fn trg(self) -> &'a mut crate::W<REG> {
        self.variant(Hchflush::Trg)
    }
}
impl R {
    #[doc = "Bit 0 - Cache Enable. This bit is used to enable the cache. Disabling the cache will flush it"]
    #[inline(always)]
    pub fn cchen(&self) -> CchenR {
        CchenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - Line Buffer Enable. This bit is used to enable the Line buffer on system bus Interface. Disabling the Line buffer will flush it"]
    #[inline(always)]
    pub fn linen(&self) -> LinenR {
        LinenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Replacement policy for Cache."]
    #[inline(always)]
    pub fn rpolicy(&self) -> RpolicyR {
        RpolicyR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Cache Hit/Miss Count Enable."]
    #[inline(always)]
    pub fn cnten(&self) -> CntenR {
        CntenR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Cache Enable. This bit is used to enable the cache. Disabling the cache will flush it"]
    #[inline(always)]
    #[must_use]
    pub fn cchen(&mut self) -> CchenW<CchctlSpec> {
        CchenW::new(self, 0)
    }
    #[doc = "Bit 3 - Cache Flush. This bit is used to flush the cache on code bus Interface. This bit is self clearing. Writing 0 to this bit has no affect"]
    #[inline(always)]
    #[must_use]
    pub fn cchflush(&mut self) -> CchflushW<CchctlSpec> {
        CchflushW::new(self, 3)
    }
    #[doc = "Bit 4 - Line Buffer Enable. This bit is used to enable the Line buffer on system bus Interface. Disabling the Line buffer will flush it"]
    #[inline(always)]
    #[must_use]
    pub fn linen(&mut self) -> LinenW<CchctlSpec> {
        LinenW::new(self, 4)
    }
    #[doc = "Bit 5 - Line Buffer Flush. This bit is used to flush the Line buffer on system bus Interface. This bit is self clearing. Writing 0 to this bit has no affect"]
    #[inline(always)]
    #[must_use]
    pub fn linflush(&mut self) -> LinflushW<CchctlSpec> {
        LinflushW::new(self, 5)
    }
    #[doc = "Bit 6 - Replacement policy for Cache."]
    #[inline(always)]
    #[must_use]
    pub fn rpolicy(&mut self) -> RpolicyW<CchctlSpec> {
        RpolicyW::new(self, 6)
    }
    #[doc = "Bit 7 - Cache Hit/Miss Count Enable."]
    #[inline(always)]
    #[must_use]
    pub fn cnten(&mut self) -> CntenW<CchctlSpec> {
        CntenW::new(self, 7)
    }
    #[doc = "Bit 8 - Cache Hit/Miss Count Clear. Writing 0 to this bit has no affect"]
    #[inline(always)]
    #[must_use]
    pub fn cntclr(&mut self) -> CntclrW<CchctlSpec> {
        CntclrW::new(self, 8)
    }
    #[doc = "Bit 16 - Cache Flush for HSM Cache. This bit is used to flush the cache on HSM bus Interface. This bit is self clearing"]
    #[inline(always)]
    #[must_use]
    pub fn hchflush(&mut self) -> HchflushW<CchctlSpec> {
        HchflushW::new(self, 16)
    }
}
#[doc = "Cache Control Register. This register is used for cache control on code bus Interface. This register can only be written when CCHSTA.BUSY is 0\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cchctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cchctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CchctlSpec;
impl crate::RegisterSpec for CchctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cchctl::R`](R) reader structure"]
impl crate::Readable for CchctlSpec {}
#[doc = "`write(|w| ..)` method takes [`cchctl::W`](W) writer structure"]
impl crate::Writable for CchctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CCHCTL to value 0x91"]
impl crate::Resettable for CchctlSpec {
    const RESET_VALUE: u32 = 0x91;
}
