#[doc = "Register `FCMD` reader"]
pub type R = crate::R<FcmdSpec>;
#[doc = "Register `FCMD` writer"]
pub type W = crate::W<FcmdSpec>;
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
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn data(&mut self) -> DataW<FcmdSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcmd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcmd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FcmdSpec;
impl crate::RegisterSpec for FcmdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcmd::R`](R) reader structure"]
impl crate::Readable for FcmdSpec {}
#[doc = "`write(|w| ..)` method takes [`fcmd::W`](W) writer structure"]
impl crate::Writable for FcmdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCMD to value 0"]
impl crate::Resettable for FcmdSpec {
    const RESET_VALUE: u32 = 0;
}
