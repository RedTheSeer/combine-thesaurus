void *memalign(unsigned long a,unsigned long b){return 0;} void free(void*p){} void abort(void){for(;;);}
void *memcpy(void*a,const void*b,unsigned long n){return a;} void *memmove(void*a,const void*b,unsigned long n){return a;}
void *memset(void*a,int b,unsigned long n){return a;} int memcmp(const void*a,const void*b,unsigned long n){return 0;}
