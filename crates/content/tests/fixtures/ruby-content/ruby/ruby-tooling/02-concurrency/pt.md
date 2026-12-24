+++
title = "Exemplos"
npc = "Mestra Lia"
hello = ["Vamos rodar Ruby."]
after = "Cada saída veio de uma execução."
+++

# Exemplos do executor

- Cada arquivo roda sozinho.

## threads.rb

```ruby
results = Queue.new
workers = 4.times.map do |number|
  Thread.new { results << (number * number) }
end
workers.each(&:join)
squares = Array.new(results.size) { results.pop }
p squares.sort

counter = Fiber.new do
  Fiber.yield 1
  Fiber.yield 2
  3
end
p [counter.resume, counter.resume, counter.resume]
```

```output
[0, 1, 4, 9]
[1, 2, 3]
```

## ractor.rb

```ruby
workers = [1, 2, 3].map do |number|
  Ractor.new(number) { |value| value * value }
end
puts workers.sum(&:value)
```

```output
14
ractor.rb:2: warning: Ractor API is experimental and may change in future versions of Ruby.
```

## loopback.rb

```ruby
require "async"
require "socket"

Async do |task|
  server = TCPServer.new("127.0.0.1", 0)
  port = server.addr[1]

  answering = task.async do
    client = server.accept
    client.puts "pong"
    client.close
  end
  asking = task.async do
    socket = TCPSocket.new("127.0.0.1", port)
    puts socket.gets
    socket.close
  end

  [answering, asking].each(&:wait)
  server.close
end
```

```output
pong
```
