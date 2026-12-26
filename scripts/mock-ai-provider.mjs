#!/usr/bin/env node
// Test-only local OpenAI-compatible mock provider for AI screenshots/tests.
// No real key is needed; it records whether vision image content arrived.
import { createServer } from 'node:http';
import { appendFileSync, writeFileSync } from 'node:fs';

const port = Number(process.env.SANFORGE_MOCK_AI_PORT || 4831);
const logPath = process.env.SANFORGE_MOCK_AI_LOG || '/tmp/opencode/mock-provider.log';
writeFileSync(logPath, 'mock provider started\n');

const objectId = '30000000-0000-4000-8000-000000000001';

function reply(content, toolCalls = []) {
  return {
    choices: [
      {
        message: {
          role: 'assistant',
          content,
          ...(toolCalls.length ? { tool_calls: toolCalls } : {}),
        },
        finish_reason: toolCalls.length ? 'tool_calls' : 'stop',
      },
    ],
    usage: { prompt_tokens: 120, completion_tokens: 40 },
  };
}

function toolCall(id, name, args) {
  return { id, type: 'function', function: { name, arguments: JSON.stringify(args) } };
}

const server = createServer((req, res) => {
  let body = '';
  req.on('data', (c) => (body += c));
  req.on('end', () => {
    let parsed = {};
    try {
      parsed = JSON.parse(body);
    } catch {
      /* ignore */
    }
    const messages = parsed.messages ?? [];
    const flat = JSON.stringify(messages);
    const hasToolResult = messages.some((m) => typeof m.content === 'string' && m.content.includes('نتیجهٔ ابزار'));
    const sawImage = flat.includes('image_url');
    appendFileSync(logPath, `req messages=${messages.length} toolResult=${hasToolResult} vision=${sawImage}\n`);
    const lastUser = [...messages].reverse().find((m) => m.role === 'user');
    const lastUserText =
      typeof lastUser?.content === 'string'
        ? lastUser.content
        : Array.isArray(lastUser?.content)
          ? lastUser.content.map((p) => p.text ?? '').join(' ')
          : '';

    let out;
    if (lastUserText.includes('تست بوت')) {
      if (!hasToolResult) {
        out = reply('باشه، اول اعتبارسنجی و بعد تست بوت هر دو سرور رو می‌گیرم.', [
          toolCall('c-boot-1', 'validate.run', {}),
          toolCall('c-boot-2', 'export.test', {}),
        ]);
      } else {
        out = reply('اعتبارسنجی و تست بوت انجام شد؛ نتیجه رو توی چک‌لیست بالا می‌بینی.');
      }
    } else if (hasToolResult) {
      out = reply('ستون روی نقشه گذاشته شد؛ حذفش طبق قانون امنیتی منتظر تأیید صریح توئه. بعد از تأیید می‌تونیم تست بوت هم بگیریم.');
    } else {
      out = reply('اول یه ستون نزدیک لوس سانتوس می‌ذارم و حذفش رو برای تأیید پیشنهاد می‌دم.', [
        toolCall('c-add-1', 'command.propose', {
          transaction: {
            label_fa: 'گذاشتن ستون توسط ایجنت',
            commands: [
              {
                type: 'place_object',
                id: objectId,
                name: 'ستون ایجنت',
                model: 1225,
                pos: { x: 1505.0, y: -1695.0, z: 15.0 },
                rot: { x: 0.0, y: 0.0, z: 0.0 },
              },
            ],
          },
        }),
        toolCall('c-del-2', 'command.propose', {
          transaction: {
            label_fa: 'حذف ستون آزمایشی توسط ایجنت',
            commands: [{ type: 'remove_node', id: objectId }],
          },
        }),
      ]);
    }
    const payload = JSON.stringify(out);
    res.writeHead(200, { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(payload) });
    res.end(payload);
  });
});
server.listen(port, '127.0.0.1', () => console.log(`mock AI provider on ${port}`));
