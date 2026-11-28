# BRG-RELAY-001

## 実装範囲

`wakeup.js` に会話URL正規化、60/90秒周期、アラーム名、周期重複防止、送信抑止理由を分離した。Background Service Workerは会話レコードを`chrome.storage.local`に保存し、会話ごとに`chrome.alarms`を復元する。Popupから現在会話の登録・解除、周期変更、全停止・全再開、最終試行・見送り理由を操作できる。

## 送信経路の境界

監督GPTへの送信は、既存Content Scriptが検出した通常Composerへ固定文言を入力し、既存の通常送信ボタンを`click()`する。非公開API、認証情報、承認操作は使わない。送信直前に抑止条件を再確認し、Composerのクリアまたはユーザー発言のDOM反映を確認できない場合は`SEND_CONFIRMATION_UNKNOWN`として成功扱いにしない。

## 試験

Node.jsによる`wakeup.js`の決定論的ローカル試験で、URL正規化、周期値の許容範囲、抑止条件、未知状態のfail-closed、周期キーの重複防止を確認する。Composer送信はChrome実機でのみ受入確認する。
