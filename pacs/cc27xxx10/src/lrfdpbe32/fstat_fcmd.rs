#[doc = "Register `FSTAT_FCMD` reader"]
pub type R = crate::R<FstatFcmdSpec>;
#[doc = "Register `FSTAT_FCMD` writer"]
pub type W = crate::W<FstatFcmdSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Data {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    FifoCommit = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    FifoDiscard = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    FifoRetry = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    FifoDealloc = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    FifoReset = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    RxfifoRetry = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    RxfifoDiscard = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    RxfifoCommit = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    TxfifoReset = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    TxfifoDealloc = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    TxfifoRetry = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    TxfifoDiscard = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    TxfifoCommit = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    RxfifoDealloc = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    RxfifoReset = 1,
}
impl From<Data> for u8 {
    #[inline(always)]
    fn from(variant: Data) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Data {
    type Ux = u8;
}
impl crate::IsEnum for Data {}
#[doc = "Field `DATA` writer - Internal. Only to be used through TI provided API."]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 8, Data>;
impl<'a, REG> DataW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifo_commit(self) -> &'a mut crate::W<REG> {
        self.variant(Data::FifoCommit)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifo_discard(self) -> &'a mut crate::W<REG> {
        self.variant(Data::FifoDiscard)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifo_retry(self) -> &'a mut crate::W<REG> {
        self.variant(Data::FifoRetry)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifo_dealloc(self) -> &'a mut crate::W<REG> {
        self.variant(Data::FifoDealloc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifo_reset(self) -> &'a mut crate::W<REG> {
        self.variant(Data::FifoReset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_retry(self) -> &'a mut crate::W<REG> {
        self.variant(Data::RxfifoRetry)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_discard(self) -> &'a mut crate::W<REG> {
        self.variant(Data::RxfifoDiscard)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_commit(self) -> &'a mut crate::W<REG> {
        self.variant(Data::RxfifoCommit)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_reset(self) -> &'a mut crate::W<REG> {
        self.variant(Data::TxfifoReset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_dealloc(self) -> &'a mut crate::W<REG> {
        self.variant(Data::TxfifoDealloc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_retry(self) -> &'a mut crate::W<REG> {
        self.variant(Data::TxfifoRetry)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_discard(self) -> &'a mut crate::W<REG> {
        self.variant(Data::TxfifoDiscard)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfifo_commit(self) -> &'a mut crate::W<REG> {
        self.variant(Data::TxfifoCommit)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_dealloc(self) -> &'a mut crate::W<REG> {
        self.variant(Data::RxfifoDealloc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfifo_reset(self) -> &'a mut crate::W<REG> {
        self.variant(Data::RxfifoReset)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxfull> for bool {
    #[inline(always)]
    fn from(variant: Rxfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXFULL` reader - Internal. Only to be used through TI provided API."]
pub type RxfullR = crate::BitReader<Rxfull>;
impl RxfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxfull {
        match self.bits {
            true => Rxfull::True,
            false => Rxfull::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxfull::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxfull::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxempty> for bool {
    #[inline(always)]
    fn from(variant: Rxempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type RxemptyR = crate::BitReader<Rxempty>;
impl RxemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxempty {
        match self.bits {
            true => Rxempty::True,
            false => Rxempty::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxempty::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxempty::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxovfl> for bool {
    #[inline(always)]
    fn from(variant: Rxovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXOVFL` reader - Internal. Only to be used through TI provided API."]
pub type RxovflR = crate::BitReader<Rxovfl>;
impl RxovflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxovfl {
        match self.bits {
            true => Rxovfl::True,
            false => Rxovfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxovfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxovfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxunfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Rxunfl> for bool {
    #[inline(always)]
    fn from(variant: Rxunfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXUNFL` reader - Internal. Only to be used through TI provided API."]
pub type RxunflR = crate::BitReader<Rxunfl>;
impl RxunflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxunfl {
        match self.bits {
            true => Rxunfl::True,
            false => Rxunfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Rxunfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Rxunfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txfull> for bool {
    #[inline(always)]
    fn from(variant: Txfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXFULL` reader - Internal. Only to be used through TI provided API."]
pub type TxfullR = crate::BitReader<Txfull>;
impl TxfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txfull {
        match self.bits {
            true => Txfull::True,
            false => Txfull::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txfull::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txfull::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txempty> for bool {
    #[inline(always)]
    fn from(variant: Txempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type TxemptyR = crate::BitReader<Txempty>;
impl TxemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txempty {
        match self.bits {
            true => Txempty::True,
            false => Txempty::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txempty::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txempty::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txovfl> for bool {
    #[inline(always)]
    fn from(variant: Txovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXOVFL` reader - Internal. Only to be used through TI provided API."]
pub type TxovflR = crate::BitReader<Txovfl>;
impl TxovflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txovfl {
        match self.bits {
            true => Txovfl::True,
            false => Txovfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txovfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txovfl::False
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txunfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    True = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    False = 0,
}
impl From<Txunfl> for bool {
    #[inline(always)]
    fn from(variant: Txunfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXUNFL` reader - Internal. Only to be used through TI provided API."]
pub type TxunflR = crate::BitReader<Txunfl>;
impl TxunflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txunfl {
        match self.bits {
            true => Txunfl::True,
            false => Txunfl::False,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_true(&self) -> bool {
        *self == Txunfl::True
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_false(&self) -> bool {
        *self == Txunfl::False
    }
}
impl R {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxfull(&self) -> RxfullR {
        RxfullR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxempty(&self) -> RxemptyR {
        RxemptyR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxovfl(&self) -> RxovflR {
        RxovflR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxunfl(&self) -> RxunflR {
        RxunflR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txfull(&self) -> TxfullR {
        TxfullR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txempty(&self) -> TxemptyR {
        TxemptyR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txovfl(&self) -> TxovflR {
        TxovflR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txunfl(&self) -> TxunflR {
        TxunflR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn data(&mut self) -> DataW<FstatFcmdSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fstat_fcmd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fstat_fcmd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FstatFcmdSpec;
impl crate::RegisterSpec for FstatFcmdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fstat_fcmd::R`](R) reader structure"]
impl crate::Readable for FstatFcmdSpec {}
#[doc = "`write(|w| ..)` method takes [`fstat_fcmd::W`](W) writer structure"]
impl crate::Writable for FstatFcmdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FSTAT_FCMD to value 0"]
impl crate::Resettable for FstatFcmdSpec {
    const RESET_VALUE: u32 = 0;
}
