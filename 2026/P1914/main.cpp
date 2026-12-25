#include <iostream>
#include <string>
using namespace std;
void shift(char & raw,int offset){
    int rawoffset=(int)(raw-'a');
    int resoffset=(rawoffset+offset)%26;
    raw = (char)(resoffset+'a');
}

int main()
{
    int n;
    cin>>n;
    string s;
    cin>>s;
    for (auto & to : s){
        shift(to,n);
    }
    cout<<s;
    return 0;
}
