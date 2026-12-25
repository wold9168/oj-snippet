#include <iostream>
#include <cmath>
#include <string>
#include <cstring>
using namespace std;

bool isprime(int x)
{
    if (x<=1) return false;
    for(int i=2; i<=sqrt(x); i++)
    {
        if (x%i==0) return false;
    }
    return true;
}
inline int geti(char x)
{
    return (int)(x-'a');
}

int main()
{
    string s;
    cin>>s;
    int cnt[100];
    int maxi=-1,mini=0x1f1f1f1f;
    memset(cnt,0,sizeof(cnt));
    for(const auto &to: s)
    {
        cnt[geti(to)]++;
        int c = cnt[geti(to)];
    }
    for(int i=0;i<100;i++){
        const int & to = cnt[i];
        //cout<<to<<' ';
        if (to > maxi) maxi = to;
        if (to < mini && to!=0) mini = to;
    }
    //cout<<endl<<maxi<<' '<<mini<<endl;
    if (isprime(maxi-mini))
    {
        cout<<"Lucky Word"<<endl<<maxi-mini;
    }
    else
    {
        cout<<"No Answer"<<endl<<0;
    }
    return 0;
}
