# 使用方法
1. 設定<br>custom_activiti_discord_rpc/datas/discord_datas.json<br>に`discord_appID`と書かれている場所があるのでそこにディスコードアプリケーションのアプリIDを入れてください
2. 実行<br>custom_activiti_discord_rpc<br>に移動し`cargo run`で実行できます

# カスタムアクティビティの仕様
- Rust製
- RPCの動作変更はjson変更で可能
- プロセスごとに動作を変更させることも可能

## jsonのテンプレート
- activity_datas.jsonのテンプレートについて書きます。
- 基本的なjsonの形はこうなっています
```json
{
    "process_datas":[
        {
            "process_name":"識別したいプロセス名",
            "activity_datas":{
                "details":"表示中の詳細",
                "state":"表示中状態",
                "timestamp":{
                    "start":開始(Unixエポック秒),
                    "end":終わり(Unixエポック秒)
                },
                "assets":{
                    "large_image":"大画像名",
                    "large_text":"大画像ホバー",
                    "small_image":"小画像名",
                    "small_text":"小画像ホバー"
                },
                "party":{
                    "id":"パーティーID",
                    "size":[現在の数, 最大数]
                },
                "buttons":[
                    {
                        "label":"ラベル名",
                        "url":"URL"
                    },
                    {
                        "label":"ラベル名",
                        "url":"URL"
                    }
                ],
                "activity_type":"アクティビティタイプ(ディスコードRPC公式資料参照)"
            },
            "add_data":{
                "type":"追加機能の構造体名",
                "data":{
                    追加機能内容
                }
            }
        }
    ]
}
```
- 基本的にプロセス登録はいくつでも可能です。<br>また識別プロセスの優先度は上に行けば行くほど高くなります。
- activity_typeというプロパティはディスコードRPCの公式資料を見たうえで設定をしてください。
- add_dataプロパティはExtensions.rsに処理プログラムが書かれてあります。
## プロセスごとの特別動作を追加する方法
- プロセスごとの特別な動作を追加する方法としてExtensions.rs内にある特定のトレイトを持った構造体をjson側で指定をすることで動的なステータス変更が可能になります。
### 手順
1. 特定のプロセスで特殊な動作をさせたい場合Extensions.rsに特殊な動作をするときに必要な情報を持つ構造体を作りExecutionトレイトを持たせてください。
2. 作った構造体をExtensions.rsファイルの一番下にあるAdd_dataという列挙体に<br>json側に入力する構造体名(構造体名)<br>とAdd_dataに要素を追加してください。
3. activity_datas.jsonのadd_data内のtypeプロパティにjson側に入力する構造体名を入れ想定した内容を入れる。
4. プログラムをコンパイルし実行することで想定した動作をするようになります。