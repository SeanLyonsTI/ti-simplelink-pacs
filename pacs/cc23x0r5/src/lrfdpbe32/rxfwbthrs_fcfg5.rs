#[doc = "Register `RXFWBTHRS_FCFG5` reader"]
pub type R = crate::R<RxfwbthrsFcfg5Spec>;
#[doc = "Register `RXFWBTHRS_FCFG5` writer"]
pub type W = crate::W<RxfwbthrsFcfg5Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dmareq {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    TxfifoCommit = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    TxfifoDiscard = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    TxfifoRetry = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    TxfifoDealloc = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    TxfifoReset = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    TxwrbthrMet = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    TxrdbthrMet = 9,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    RxfifoCommit = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    RxfifoDiscard = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    RxfifoRetry = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    RxfifoDealloc = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    RxfifoReset = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    RxwrbthrMet = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    RxrdbthrMet = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    None = 0,
}
impl From<Dmareq> for u8 {
    #[inline(always)]
    fn from(variant: Dmareq) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dmareq {
    type Ux = u8;
}
impl crate::IsEnum for Dmareq {}
#[doc = "Field `DMAREQ` reader - Internal. Only to be used through TI provided API."]
pub type DmareqR = crate::FieldReader<Dmareq>;
impl DmareqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dmareq> {
        match self.bits {
            15 => Some(Dmareq::TxfifoCommit),
            14 => Some(Dmareq::TxfifoDiscard),
            13 => Some(Dmareq::TxfifoRetry),
            12 => Some(Dmareq::TxfifoDealloc),
            11 => Some(Dmareq::TxfifoReset),
            10 => Some(Dmareq::TxwrbthrMet),
            9 => Some(Dmareq::TxrdbthrMet),
            7 => Some(Dmareq::RxfifoCommit),
            6 => Some(Dmareq::RxfifoDiscard),
            5 => Some(Dmareq::RxfifoRetry),
            4 => Some(Dmareq::RxfifoDealloc),
            3 => Some(Dmareq::RxfifoReset),
            2 => Some(Dmareq::RxwrbthrMet),
            1 => Some(Dmareq::RxrdbthrMet),
            0 => Some(Dmareq::None),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifo_commit(&self) -> bool {
        *self == Dmareq::TxfifoCommit
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifo_discard(&self) -> bool {
        *self == Dmareq::TxfifoDiscard
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifo_retry(&self) -> bool {
        *self == Dmareq::TxfifoRetry
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifo_dealloc(&self) -> bool {
        *self == Dmareq::TxfifoDealloc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifo_reset(&self) -> bool {
        *self == Dmareq::TxfifoReset
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txwrbthr_met(&self) -> bool {
        *self == Dmareq::TxwrbthrMet
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txrdbthr_met(&self) -> bool {
        *self == Dmareq::TxrdbthrMet
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifo_commit(&self) -> bool {
        *self == Dmareq::RxfifoCommit
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifo_discard(&self) -> bool {
        *self == Dmareq::RxfifoDiscard
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifo_retry(&self) -> bool {
        *self == Dmareq::RxfifoRetry
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifo_dealloc(&self) -> bool {
        *self == Dmareq::RxfifoDealloc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifo_reset(&self) -> bool {
        *self == Dmareq::RxfifoReset
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxwrbthr_met(&self) -> bool {
        *self == Dmareq::RxwrbthrMet
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxrdbthr_met(&self) -> bool {
        *self == Dmareq::RxrdbthrMet
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Dmareq::None
    }
}
#[doc = "Field `DMAREQ` writer - Internal. Only to be used through TI provided API."]
pub type DmareqW<'a, REG> = crate::FieldWriter<'a, REG, 5, Dmareq>;
impl<'a, REG> DmareqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_commit(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxfifoCommit)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_discard(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxfifoDiscard)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_retry(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxfifoRetry)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_dealloc(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxfifoDealloc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_reset(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxfifoReset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txwrbthr_met(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxwrbthrMet)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txrdbthr_met(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::TxrdbthrMet)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_commit(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxfifoCommit)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_discard(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxfifoDiscard)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_retry(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxfifoRetry)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_dealloc(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxfifoDealloc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_reset(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxfifoReset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxwrbthr_met(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxwrbthrMet)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxrdbthr_met(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::RxrdbthrMet)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Dmareq::None)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dmasreq {
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Txfifofree = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Txfifomd = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Rxfifofree = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Rxfifomd = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    None = 0,
}
impl From<Dmasreq> for u8 {
    #[inline(always)]
    fn from(variant: Dmasreq) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Dmasreq {
    type Ux = u8;
}
impl crate::IsEnum for Dmasreq {}
#[doc = "Field `DMASREQ` reader - Internal. Only to be used through TI provided API."]
pub type DmasreqR = crate::FieldReader<Dmasreq>;
impl DmasreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Dmasreq> {
        match self.bits {
            4 => Some(Dmasreq::Txfifofree),
            3 => Some(Dmasreq::Txfifomd),
            2 => Some(Dmasreq::Rxfifofree),
            1 => Some(Dmasreq::Rxfifomd),
            0 => Some(Dmasreq::None),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifofree(&self) -> bool {
        *self == Dmasreq::Txfifofree
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txfifomd(&self) -> bool {
        *self == Dmasreq::Txfifomd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifofree(&self) -> bool {
        *self == Dmasreq::Rxfifofree
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxfifomd(&self) -> bool {
        *self == Dmasreq::Rxfifomd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Dmasreq::None
    }
}
#[doc = "Field `DMASREQ` writer - Internal. Only to be used through TI provided API."]
pub type DmasreqW<'a, REG> = crate::FieldWriter<'a, REG, 3, Dmasreq>;
impl<'a, REG> DmasreqW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifofree(self) -> &'a mut crate::W<REG> {
        self.variant(Dmasreq::Txfifofree)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifomd(self) -> &'a mut crate::W<REG> {
        self.variant(Dmasreq::Txfifomd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifofree(self) -> &'a mut crate::W<REG> {
        self.variant(Dmasreq::Rxfifofree)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifomd(self) -> &'a mut crate::W<REG> {
        self.variant(Dmasreq::Rxfifomd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Dmasreq::None)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Bytes {
    #[doc = "1023: Internal. Only to be used through TI provided API."]
    Allones = 1023,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Bytes> for u16 {
    #[inline(always)]
    fn from(variant: Bytes) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bytes {
    type Ux = u16;
}
impl crate::IsEnum for Bytes {}
#[doc = "Field `BYTES` reader - Internal. Only to be used through TI provided API."]
pub type BytesR = crate::FieldReader<Bytes>;
impl BytesR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Bytes> {
        match self.bits {
            1023 => Some(Bytes::Allones),
            0 => Some(Bytes::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Bytes::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Bytes::Allzeros
    }
}
#[doc = "Field `BYTES` writer - Internal. Only to be used through TI provided API."]
pub type BytesW<'a, REG> = crate::FieldWriter<'a, REG, 10, Bytes>;
impl<'a, REG> BytesW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Bytes::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Bytes::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dmareq(&self) -> DmareqR {
        DmareqR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 6:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dmasreq(&self) -> DmasreqR {
        DmasreqR::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bytes(&self) -> BytesR {
        BytesR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dmareq(&mut self) -> DmareqW<RxfwbthrsFcfg5Spec> {
        DmareqW::new(self, 0)
    }
    #[doc = "Bits 6:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dmasreq(&mut self) -> DmasreqW<RxfwbthrsFcfg5Spec> {
        DmasreqW::new(self, 6)
    }
    #[doc = "Bits 16:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bytes(&mut self) -> BytesW<RxfwbthrsFcfg5Spec> {
        BytesW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`rxfwbthrs_fcfg5::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`rxfwbthrs_fcfg5::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfwbthrsFcfg5Spec;
impl crate::RegisterSpec for RxfwbthrsFcfg5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfwbthrs_fcfg5::R`](R) reader structure"]
impl crate::Readable for RxfwbthrsFcfg5Spec {}
#[doc = "`write(|w| ..)` method takes [`rxfwbthrs_fcfg5::W`](W) writer structure"]
impl crate::Writable for RxfwbthrsFcfg5Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets RXFWBTHRS_FCFG5 to value 0"]
impl crate::Resettable for RxfwbthrsFcfg5Spec {
    const RESET_VALUE: u32 = 0;
}
