# Prints the SHA-256 of the canonical form of each dataset of a file, one per line, or `-`.
require 'digest'
require 'timeout'
require 'rdf'
require 'rdf/nquads'
require 'rdf/normalize'
File.read(ARGV.fetch(0), encoding: 'UTF-8').split(/^#.*\n/).reject(&:empty?).each do |text|
  hash = begin
    Timeout.timeout(5) do
      dataset = RDF::Repository.new << RDF::NQuads::Reader.new(text)
      Digest::SHA256.hexdigest(dataset.dump(:normalize, algorithm: :rdfc10))
    end
  rescue StandardError, Timeout::Error => e
    warn "#{e.class}: #{e.message}"[0, 150]
    '-'
  end
  puts hash
end
